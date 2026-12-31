// A claim without its scope is a slogan. Check that each published claim has all the parts.
use std::collections::HashMap;

const PARTS: [&str; 7] =
    ["property", "commit", "status", "assumes", "excludes", "reproduce", "reviewer"];

fn main() {
    let claims = [
        ("the ledger is verified", HashMap::from([("property", "ledger")])),
        (
            "charge_once moves pages at most once",
            HashMap::from([
                ("property", "charge_once: one charge per account value"),
                ("commit", "3237c14"),
                ("status", "not yet proved"),
                ("assumes", "trusted base; no axioms"),
                ("excludes", "restarts, network, printer"),
                ("reproduce", "scripts/check.sh"),
                ("reviewer", "none yet"),
            ]),
        ),
    ];
    for (title, claim) in claims {
        let missing: Vec<&str> = PARTS
            .into_iter()
            .filter(|part| claim.get(part).is_none_or(|text| text.is_empty()))
            .collect();
        let verdict = if missing.is_empty() {
            "complete".to_string()
        } else {
            format!("missing {}", missing.join(", "))
        };
        println!("{title:?}: {verdict}");
        match claim.get("status") {
            Some(&status) if status != "proved" => println!("   may be published only as: {status}"),
            _ => {}
        }
    }
}
