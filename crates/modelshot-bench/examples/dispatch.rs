//! Trusted authoring example. Generate a pack once and use its JSON as data.
//! The application never imports or executes this Rust file.
use modelshot_bench::{Example, Family, Pack, Rubric};
use serde_json::json;
use std::io::Write;

fn variant(closed: &str, rush: bool, permit: bool) -> Example {
    let north = 5 + 6 + if rush { 7 } else { 0 };
    let south = 4 + 8 + if permit { 0 } else { 3 };
    let times = [("direct", 14), ("north", north), ("south", south)];
    let (route, minutes) = times
        .into_iter()
        .filter(|(route, _)| *route != closed)
        .min_by_key(|(_, minutes)| *minutes)
        .expect("at most one of three routes is closed");
    Example {
        prompt: format!(
            "Find the fastest open route. Direct takes 14 minutes. North has legs of 5 and 6 minutes plus 7 minutes in rush hour. South has legs of 4 and 8 minutes plus 3 minutes without a permit. The {closed} route is closed. Rush hour is {rush}. Permit present = {permit}. Return only a JSON object with two keys, \"route\" (lowercase name) and \"minutes\" (integer)."
        ),
        reference: json!({"route":route, "minutes":minutes}).to_string(),
        rationale: format!(
            "Direct takes 14, north takes {north} and south takes {south} minutes. Eliminate {closed}. The lowest remaining time is {minutes} via {route}."
        ),
    }
}

fn build() -> Pack {
    let mut variants = Vec::new();
    for closed in ["north", "south", "direct"] {
        for rush in [false, true] {
            for permit in [false, true] {
                variants.push(variant(closed, rush, permit));
            }
        }
    }
    Pack {
        manifest: None,
        name: "dispatch".into(),
        version: "1".into(),
        families: vec![Family {
            category: "reasoning".into(),
            skill: "route-planning".into(),
            difficulty: 2,
            rubric: Rubric::JsonFields,
            variants,
        }],
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = build();
    pack.validate()?;
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &pack)?;
    writeln!(out)?;
    Ok(())
}
