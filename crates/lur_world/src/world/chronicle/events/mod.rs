//! The event registry. Each event kind is a file here named after its
//! `event` name in chronicle.json, holding a params struct that implements
//! `Process`. To add one, write the file and add a line to `registry!` below.

use super::Process;
use serde::de::DeserializeOwned;

mod town_dress;

/// One event kind: its name in chronicle.json, how to read its fields, and
/// the library entries it falls back on for fields an event leaves out
/// (`Defaults`), which no file spells, so `worldload::reach` adds them.
pub struct EventType {
    pub name: &'static str,
    pub parse: Parse,
    pub defaults: Defaults,
}

/// The library entries event `e` (its object in chronicle.json) uses without
/// naming them.
pub type Defaults = fn(&serde_json::Value, &crate::library::Library) -> Vec<&'static str>;

fn no_defaults(_: &serde_json::Value, _: &crate::library::Library) -> Vec<&'static str> {
    Vec::new()
}

/// Whether event `e` leaves `field` out.
pub(crate) fn left_out(e: &serde_json::Value, field: &str) -> bool {
    e.get(field).is_none_or(|v| v.is_null())
}

/// Reads an event's own fields, passing each key it doesn't know to the
/// callback.
pub type Parse = fn(serde_json::Value, &mut dyn FnMut(String)) -> Result<Box<dyn Process>, serde_json::Error>;

fn parse<T: DeserializeOwned + Process + 'static>(v: serde_json::Value, unknown: &mut dyn FnMut(String)) -> Result<Box<dyn Process>, serde_json::Error> {
    Ok(Box::new(crate::library::parse_known::<T>(v, unknown)?))
}

/// `module: Type` per event kind: declares `mod module;` and registers `Type`
/// under the name `module`. `module: Type => defaults` names the function
/// that lists what it falls back on (`Defaults`).
macro_rules! registry {
    ($($name:ident: $ty:ident $(=> $defaults:path)?,)*) => {
        $(pub mod $name;)*
        pub const EVENTS: &[EventType] = &[$(EventType {
            name: stringify!($name),
            parse: parse::<$name::$ty>,
            defaults: registry!(@defaults $($defaults)?),
        },)*];
    };
    (@defaults $d:path) => { $d };
    (@defaults) => { no_defaults };
}

registry! {
    landmass: Landmass,
    volcano: Volcano,
    ashfall: Ashfall,
    impact: Impact,
    bloom: Bloom,
    realm: RealmEvent,
    river: River,
    lake: Lake,
    avulsion: Avulsion,
    deposit: Deposit,
    settlement: Settlement,
    place: Place,
    abandon: Abandon,
    fire: Fire,
    region: Region,
    escarpment: Escarpment,
    lava_tube: LavaTube,
    cave_system: CaveSystem,
    find: Find,
    passage: Passage,
    tower: TowerEvent,
    skeleton: Skeleton,
    erode_rims: ErodeRims,
    path: Path,
    moisture: Moisture,
    canyon: Canyon,
    vale: Vale,
    mesa: Mesa,
    road: Road,
    track: Track,
    circuit: Circuit => circuit::defaults_used,
    spires: Spires,
    reef: Reef,
    dunes: Dunes,
    heightmap: Heightmap,
    city: City => city::defaults_used,
    subside: Subside,
    bayou: Bayou,
    earthwork: Earthwork,
    area: AreaEvent,
    sign: SignEvent => sign::defaults_used,
    lamp: LampEvent,
    ribbon: Ribbon,
    route: Route,
    stairs: Stairs,
    network: Network,
    village: Village,
    town: Town => town::defaults_used,
    fields: FieldsEvent => town::defaults_used,
    watercourse: Watercourse,
    trough: Trough,
    cirque: Cirque,
    fell: Fell,
    spring: Spring,
    dip: Dip,
    sea_ice: SeaIce,
    icefall: Icefall,
    coral_reef: CoralReef => coral_reef::defaults_used,
    atoll: Atoll => atoll::defaults_used,
    cenote: Cenote,
    vent: Vent,
    terrain: Terrain,
    drainage: Drainage,
    glaciate: Glaciate,
    glacier: Glacier,
    seat: Seat,
    strandline: Strandline,
    canopy_town: CanopyTown,
    flags: Flags,
    kites: Kites,
    roost: Roost,
    pahoehoe: Pahoehoe,
}

/// The library entries event `e` (its object in chronicle.json) uses without
/// naming them: what its code falls back on for the fields `e` leaves out.
/// No file spells these, so `worldload::reach` adds them to the world's
/// reach. An event that names a library entry in code lists it here.
pub fn defaults_used(e: &serde_json::Value, lib: &crate::library::Library) -> Vec<&'static str> {
    e.get("event").and_then(|v| v.as_str()).and_then(find).map(|t| (t.defaults)(e, lib)).unwrap_or_default()
}

pub fn find(name: &str) -> Option<&'static EventType> {
    EVENTS.iter().find(|e| e.name == name)
}

/// The error for an `event` name the registry doesn't have, worded as serde
/// words an unknown enum variant.
pub fn unknown(name: &str) -> String {
    let names: Vec<String> = EVENTS.iter().map(|e| format!("`{}`", e.name)).collect();
    format!("unknown variant `{name}`, expected one of {}", names.join(", "))
}
