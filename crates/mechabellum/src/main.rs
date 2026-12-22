#![allow(dead_code)]

mod cli_args;

use cli_args::{Args, Command};

use clap::Parser;

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use mechabellum::*;

fn main() {
    env_logger::init();
    let args = Args::parse();

    if let Some(Command::Validate { dir }) = &args.command {
        let mut checked = 0;
        let mut flagged = 0;
        let mut counts = std::collections::BTreeMap::<&str, usize>::new();
        for entry in fs::read_dir(dir).expect("Unable to read directory") {
            let path = entry.expect("directory entry").path();
            if !path.extension().is_some_and(|e| e == "grbr" || e == "xml") {
                continue;
            }
            let Ok(record) = BattleRecord::new_from_file(&path, false) else {
                continue;
            };
            checked += 1;
            let problems = record.validate();
            if !problems.is_empty() {
                flagged += 1;
                for p in &problems {
                    *counts.entry(p.code).or_default() += 1;
                }
                println!("{}: {}", path.display(), problems[0].detail);
            }
        }
        println!("checked {checked}, flagged {flagged}, by check: {counts:?}");
        return;
    }

    if let Some(Command::Board { replay, round }) = &args.command {
        let record = BattleRecord::new_from_file(replay, false).expect("Unable to read replay");
        let detail = record.match_detail();
        let index = match round {
            Some(r) => r.checked_sub(1).expect("rounds start at 1"),
            None => detail.rounds.len().saturating_sub(1),
        };
        match board::Board::from_round(&detail, index) {
            Some(board) => println!("{board}"),
            None => {
                eprintln!("The replay has {} rounds.", detail.rounds.len());
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::CheckBoard { file, show }) = &args.command {
        let text = if file.as_os_str() == "-" {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                .expect("Unable to read stdin");
            text
        } else {
            fs::read_to_string(file).expect("Unable to read file")
        };
        // Every [board] block in the file, each checked for what the game wouldn't allow.
        let (mut offset, mut failed) = (0, false);
        let lower = text.to_ascii_lowercase();
        while let Some(start) = lower[offset..].find("[board") {
            let end = lower[offset + start..]
                .find("[/board]")
                .map_or(text.len(), |e| offset + start + e + "[/board]".len());
            let rest = &text[offset + start..end];
            let label = format!("board at byte {}", offset + start);
            match board::Board::parse(rest) {
                Ok(board) => {
                    let units: usize = board.sides.iter().map(|s| s.units.len()).sum();
                    if *show {
                        println!("{board}");
                    }
                    let problems = board.problems();
                    if problems.is_empty() {
                        println!("OK: {} sides, {units} units", board.sides.len());
                    } else {
                        failed = true;
                        println!("{label}: {} sides, {units} units", board.sides.len());
                        for p in problems {
                            println!("  {p}");
                        }
                    }
                }
                Err(e) => {
                    failed = true;
                    eprintln!("{label}: {e}");
                }
            }
            offset = end;
        }
        if offset == 0 {
            eprintln!("no [board] block found");
            failed = true;
        }
        if failed {
            std::process::exit(1);
        }
        return;
    }

    if let Some(Command::GenNames {
        game_dir,
        output,
        fresh,
    }) = args.command
    {
        let mut names =
            GameNames::extract_from_install(&game_dir).expect("Unable to read game install");
        let extracted: usize = names.categories.values().map(|ids| ids.len()).sum();
        let kept = match fs::read_to_string(&output) {
            Ok(old) if !fresh => {
                let old: GameNames = serde_json::from_str(&old)
                    .expect("The existing names file isn't a names table");
                names.keep_removed(&old)
            }
            _ => 0,
        };
        let json = serde_json::to_string_pretty(&names).expect("Unable to serialize names");
        fs::write(&output, json).expect("Unable to write names file");
        println!(
            "Wrote {extracted} names from version {} to {}, plus {kept} kept from the table there before",
            names.version,
            output.display()
        );
        return;
    }

    let file_or_dir = args
        .file_or_dir
        .expect("You need to pass a '-- <FILE>' in this mode");

    let files: Vec<PathBuf> = if file_or_dir.is_dir() {
        let mut v = Vec::new();
        for maybe_entry in fs::read_dir(file_or_dir).expect("Unable to open directory for reading")
        {
            let entry = maybe_entry.expect("Could not unwrap directory entry");
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .map(|s| s == "grbr" || s == "xml")
                    .unwrap_or(false)
            {
                v.push(path);
            }
        }
        v
    } else {
        vec![file_or_dir]
    };

    let (records, errors) = BattleRecord::new_from_files(&files, args.delete_original);

    println!(
        "Found {} total replays with {} successfully parsed and {} unsuccessfully",
        records.len() + errors.len(),
        records.len(),
        errors.len()
    );

    if !errors.is_empty() {
        println!("Saving errors to {}", args.error_output_file.display());
        let mut file = fs::File::create_new(args.error_output_file)
            .expect("Couldn't open error output file for writing!");
        let mut other_errors: Vec<ParseError> = Vec::new();
        for error in errors.into_iter() {
            if let ParseError::UnableToParse(_, doc, err) = error {
                let _ = file.write_all(doc.0.as_bytes());
                let _ = file.write_all(b"\n");
                let _ = file.write_all(err.0.as_bytes());
                let _ = file.write_all(b"\n");
            } else {
                other_errors.push(error);
            }
        }

        let _ = file.flush();
    }

    let overviews: Vec<BattleOverview> = records
        .iter()
        .filter_map(|r| {
            r.get_battle_overview()
                .map_err(|e| println!("Error parsing BattleOverview: {e}"))
                .ok()
        })
        .collect();

    println!("Overviews: {overviews:#?}");
}
