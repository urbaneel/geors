//! Category words: what people type for a kind of place ("airport",
//! "hospital", "νοσοκομείο") instead of its name. Indexed as alternative
//! names, so "airport" finds the aerodromes, and used when re-ranking, so
//! the aerodrome beats a bus stop named "Airport" and a road called
//! "Airport Connecting Road".

/// Category words for an OSM tag, English and Greek.
pub fn words(key: &str, value: &str) -> &'static [&'static str] {
    match (key, value) {
        ("aeroway", "aerodrome") => &["airport", "αεροδρόμιο", "αερολιμένας"],
        ("aeroway", "terminal") => &["airport", "terminal", "αεροδρόμιο"],
        ("amenity", "hospital") => &["hospital", "νοσοκομείο"],
        ("amenity", "clinic") => &["clinic", "κλινική"],
        ("amenity", "bus_station") => &["bus station", "σταθμός λεωφορείων", "κτελ"],
        ("railway", "station") | ("public_transport", "station") => &["station", "σταθμός"],
        ("railway", "subway_entrance") => &["metro", "μετρό"],
        ("amenity", "ferry_terminal") => &["port", "ferry", "λιμάνι"],
        ("landuse", "harbour") | ("harbour", "yes") => &["port", "harbour", "λιμάνι"],
        ("tourism", "museum") => &["museum", "μουσείο"],
        ("amenity", "university") => &["university", "πανεπιστήμιο"],
        ("amenity", "college") => &["college", "κολλέγιο"],
        ("amenity", "school") => &["school", "σχολείο"],
        ("shop", "mall") => &["mall", "εμπορικό κέντρο"],
        ("shop", "supermarket") => &["supermarket", "σουπερμάρκετ"],
        ("amenity", "pharmacy") => &["pharmacy", "φαρμακείο"],
        ("amenity", "police") => &["police", "αστυνομία"],
        ("amenity", "post_office") => &["post office", "ταχυδρομείο"],
        ("amenity", "townhall") => &["town hall", "δημαρχείο"],
        ("amenity", "place_of_worship") => &["church", "εκκλησία"],
        ("amenity", "grave_yard") | ("landuse", "cemetery") => {
            &["cemetery", "νεκροταφείο", "κοιμητήριο"]
        }
        ("amenity", "cinema") => &["cinema", "σινεμά"],
        ("amenity", "marketplace") => &["market", "αγορά"],
        ("leisure", "stadium") => &["stadium", "γήπεδο", "στάδιο"],
        ("leisure", "park") => &["park", "πάρκο"],
        ("natural", "beach") => &["beach", "παραλία"],
        ("tourism", "hotel") => &["hotel", "ξενοδοχείο"],
        ("historic", "archaeological_site") => &["archaeological site", "αρχαιολογικός χώρος"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_and_unknown() {
        assert_eq!(words("aeroway", "aerodrome")[0], "airport");
        assert!(words("highway", "bus_stop").is_empty());
    }
}
