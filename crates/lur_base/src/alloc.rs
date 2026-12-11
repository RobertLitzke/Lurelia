//! The game's memory allocator: the system heap, except that a thread running
//! at the lowest priority allocates from a heap of its own.
//!
//! Why: the chunk workers run at the lowest priority (`util::Priority`) and
//! allocate all the time. With the one process heap, a worker could be
//! descheduled while it held the heap's lock, and with every core busy at
//! normal priority (a build beside the game) Windows gives a starved thread
//! no time until it has waited about four seconds. Meanwhile the main thread
//! waited for that lock on its next allocation: the atlas flight measured
//! frames of 0.2 to 6 s, all in code that does nothing but allocate.
//!
//! So a low-priority thread takes a private heap (`own_heap`, called by
//! `util::set_thread_priority`), and no other thread ever takes that heap's
//! lock. Each block carries a 16-byte header naming its heap. A block freed
//! by the thread that owns its heap is freed at once; one freed by any other
//! thread is pushed onto that heap's list without a lock, and freed by the
//! owner on its next allocation. Threads at normal priority or above share
//! the process heap as before, and a worker freeing one of their blocks
//! pushes it onto the process heap's list rather than taking its lock.
//!
//! Elsewhere than Windows this is the system allocator.

#[cfg(not(windows))]
use std::alloc::System;
use std::alloc::{GlobalAlloc, Layout};

/// The allocator, for `#[global_allocator]` in the game's binary.
pub struct Split;

#[cfg(not(windows))]
unsafe impl GlobalAlloc for Split {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        System.alloc(l)
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        System.alloc_zeroed(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        System.realloc(p, l, n)
    }
}

/// Give the calling thread a heap of its own until it ends. Does nothing
/// unless `Split` is the global allocator, and nothing off Windows.
/// `LURELIA_ONE_HEAP=1` keeps every thread on the process heap, to measure
/// the difference.
pub fn own_heap() {
    #[cfg(windows)]
    if std::env::var_os("LURELIA_ONE_HEAP").is_none() {
        win::own_heap();
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicUsize, Ordering};

    type Heap = isize;
    extern "system" {
        fn GetProcessHeap() -> Heap;
        fn HeapCreate(options: u32, initial: usize, max: usize) -> Heap;
        fn HeapAlloc(heap: Heap, flags: u32, bytes: usize) -> *mut u8;
        fn HeapReAlloc(heap: Heap, flags: u32, mem: *mut u8, bytes: usize) -> *mut u8;
        fn HeapFree(heap: Heap, flags: u32, mem: *mut u8) -> i32;
        fn TlsAlloc() -> u32;
        fn TlsFree(index: u32) -> i32;
        fn TlsGetValue(index: u32) -> usize;
        fn TlsSetValue(index: u32, value: usize) -> i32;
        fn GetLastError() -> u32;
        fn SetLastError(code: u32);
    }
    const HEAP_ZERO_MEMORY: u32 = 0x8;
    const TLS_OUT_OF_INDEXES: u32 = u32::MAX;

    /// Heap slots: 0 is the process heap, the rest private heaps. A thread
    /// that finds none free stays on the process heap.
    const SLOTS: usize = 64;
    const HEADER: usize = 16;

    static HEAPS: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];
    static TAKEN: [AtomicBool; SLOTS] = [const { AtomicBool::new(false) }; SLOTS];
    /// Blocks freed by a thread that does not own their heap, linked through
    /// their first word, for the owner to free.
    static PENDING: [AtomicPtr<u8>; SLOTS] = [const { AtomicPtr::new(std::ptr::null_mut()) }; SLOTS];
    /// The thread-local slot index, plus one so 0 reads as the process heap.
    static TLS: AtomicU32 = AtomicU32::new(TLS_OUT_OF_INDEXES);

    fn heap(slot: usize) -> Heap {
        if slot == 0 {
            unsafe { GetProcessHeap() }
        } else {
            HEAPS[slot].load(Ordering::Relaxed) as Heap
        }
    }

    /// The calling thread's slot. TlsGetValue clears the thread's last
    /// error, which code between a failed call and its GetLastError must not
    /// see, so it is put back.
    fn current() -> usize {
        let i = TLS.load(Ordering::Relaxed);
        if i == TLS_OUT_OF_INDEXES {
            return 0;
        }
        unsafe {
            let e = GetLastError();
            let v = TlsGetValue(i);
            if e != 0 {
                SetLastError(e);
            }
            v.saturating_sub(1)
        }
    }

    fn tls_index() -> u32 {
        let i = TLS.load(Ordering::Acquire);
        if i != TLS_OUT_OF_INDEXES {
            return i;
        }
        let mine = unsafe { TlsAlloc() };
        match TLS.compare_exchange(TLS_OUT_OF_INDEXES, mine, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => mine,
            Err(won) => {
                if mine != TLS_OUT_OF_INDEXES {
                    unsafe { TlsFree(mine) };
                }
                won
            }
        }
    }

    /// Hands the slot back when its thread ends.
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            let slot = current();
            if slot == 0 {
                return;
            }
            drain(slot);
            unsafe { TlsSetValue(TLS.load(Ordering::Relaxed), 0) };
            TAKEN[slot].store(false, Ordering::Release);
        }
    }
    thread_local! {
        static LEAVE: Cell<Option<Leave>> = const { Cell::new(None) };
    }

    pub fn own_heap() {
        if current() != 0 {
            return;
        }
        let i = tls_index();
        if i == TLS_OUT_OF_INDEXES {
            return;
        }
        for slot in 1..SLOTS {
            if TAKEN[slot].compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_err() {
                continue;
            }
            if HEAPS[slot].load(Ordering::Relaxed) == 0 {
                let h = unsafe { HeapCreate(0, 0, 0) };
                if h == 0 {
                    TAKEN[slot].store(false, Ordering::Release);
                    return;
                }
                HEAPS[slot].store(h as usize, Ordering::Release);
            }
            unsafe { TlsSetValue(i, slot + 1) };
            LEAVE.with(|l| l.set(Some(Leave)));
            return;
        }
    }

    /// Free what other threads have left on `slot`'s list.
    fn drain(slot: usize) {
        let mut p = PENDING[slot].swap(std::ptr::null_mut(), Ordering::Acquire);
        let h = heap(slot);
        while !p.is_null() {
            let next = unsafe { *(p as *mut *mut u8) };
            unsafe { HeapFree(h, 0, p) };
            p = next;
        }
    }

    fn push(slot: usize, base: *mut u8) {
        let head = &PENDING[slot];
        let mut old = head.load(Ordering::Relaxed);
        loop {
            unsafe { *(base as *mut *mut u8) = old };
            match head.compare_exchange_weak(old, base, Ordering::Release, Ordering::Relaxed) {
                Ok(_) => return,
                Err(now) => old = now,
            }
        }
    }

    /// The header at `user - HEADER`: the slot, and how far `user` is past the
    /// start of the heap block.
    unsafe fn header(user: *mut u8) -> (usize, usize) {
        let h = user.sub(HEADER) as *const u32;
        (*h as usize, *h.add(1) as usize)
    }

    unsafe fn alloc_in(l: Layout, flags: u32) -> *mut u8 {
        let slot = current();
        if !PENDING[slot].load(Ordering::Relaxed).is_null() {
            drain(slot);
        }
        let align = l.align().max(HEADER);
        let extra = if align == HEADER { HEADER } else { HEADER + align };
        let Some(bytes) = l.size().checked_add(extra) else { return std::ptr::null_mut() };
        let base = HeapAlloc(heap(slot), flags, bytes);
        if base.is_null() {
            return base;
        }
        let user = ((base as usize + HEADER + align - 1) & !(align - 1)) as *mut u8;
        let h = user.sub(HEADER) as *mut u32;
        *h = slot as u32;
        *h.add(1) = (user as usize - base as usize) as u32;
        user
    }

    unsafe impl GlobalAlloc for Split {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            alloc_in(l, 0)
        }

        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            alloc_in(l, HEAP_ZERO_MEMORY)
        }

        unsafe fn dealloc(&self, user: *mut u8, _l: Layout) {
            let (slot, off) = header(user);
            let base = user.sub(off);
            if slot == current() {
                HeapFree(heap(slot), 0, base);
            } else {
                push(slot, base);
            }
        }

        unsafe fn realloc(&self, user: *mut u8, l: Layout, n: usize) -> *mut u8 {
            let (slot, off) = header(user);
            // Grown in place where the heap can, on the owner's own heap.
            if off == HEADER && l.align() <= HEADER && slot == current() {
                let Some(bytes) = n.checked_add(HEADER) else { return std::ptr::null_mut() };
                let base = HeapReAlloc(heap(slot), 0, user.sub(HEADER), bytes);
                return if base.is_null() { base } else { base.add(HEADER) };
            }
            let new = alloc_in(Layout::from_size_align_unchecked(n, l.align()), 0);
            if !new.is_null() {
                std::ptr::copy_nonoverlapping(user, new, l.size().min(n));
                self.dealloc(user, l);
            }
            new
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn blocks_free_across_threads_and_keep_their_alignment() {
            let a = Split;
            unsafe {
                let mut mine = Vec::new();
                for (size, align) in [(1, 1), (24, 8), (100, 16), (40, 64), (5000, 4096), (70_000, 32)] {
                    let l = Layout::from_size_align(size, align).unwrap();
                    let p = a.alloc_zeroed(l);
                    assert!(!p.is_null() && p as usize % align == 0);
                    assert!((0..size).all(|i| *p.add(i) == 0));
                    mine.push((p as usize, l));
                }
                // Freed on a thread with a heap of its own, which made its own
                // blocks too; those come back here to be freed.
                let back = std::thread::spawn(move || {
                    own_heap();
                    assert_ne!(current(), 0);
                    for (p, l) in mine {
                        Split.dealloc(p as *mut u8, l);
                    }
                    let l = Layout::from_size_align(300, 8).unwrap();
                    let mut p = Split.alloc(l);
                    *p = 7;
                    p = Split.realloc(p, l, 9000);
                    assert_eq!(*p, 7);
                    (p as usize, Layout::from_size_align(9000, 8).unwrap())
                })
                .join()
                .unwrap();
                // The worker left this thread's blocks on the process heap's
                // list, and its own block goes onto its heap's list, whose
                // slot it gave back when it ended.
                assert!(!PENDING[0].load(Ordering::Relaxed).is_null());
                a.dealloc(back.0 as *mut u8, back.1);
                let slot = (1..SLOTS).find(|&s| !PENDING[s].load(Ordering::Relaxed).is_null()).unwrap();
                assert!(!TAKEN[slot].load(Ordering::Relaxed));
                // The next allocation here frees the process heap's list.
                let p = a.alloc(Layout::from_size_align(8, 8).unwrap());
                a.dealloc(p, Layout::from_size_align(8, 8).unwrap());
                assert!(PENDING[0].load(Ordering::Relaxed).is_null());
            }
        }
    }
}
