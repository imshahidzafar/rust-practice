use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug, Default)]
struct FightGraph {
    opponents: BTreeMap<String, BTreeSet<String>>,
}

impl FightGraph {
    fn from_reader(reader: impl BufRead) -> io::Result<Self> {
        let mut graph = Self::default();
        let mut first_record = true;

        for (index, line) in reader.lines().enumerate() {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let (fighter_a, fighter_b) = line.split_once(',').ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "line {} must contain two comma-separated fighter names",
                        index + 1
                    ),
                )
            })?;
            let fighter_a = fighter_a.trim();
            let fighter_b = fighter_b.trim();

            if first_record
                && fighter_a.eq_ignore_ascii_case("fighter1")
                && fighter_b.eq_ignore_ascii_case("fighter2")
            {
                first_record = false;
                continue;
            }
            first_record = false;

            if fighter_a.is_empty() || fighter_b.is_empty() || fighter_b.contains(',') {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid bout on line {}", index + 1),
                ));
            }
            if fighter_a == fighter_b {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "a fighter cannot be matched against themself (line {})",
                        index + 1
                    ),
                ));
            }

            graph.add_bout(fighter_a, fighter_b);
        }

        Ok(graph)
    }

    fn add_bout(&mut self, fighter_a: &str, fighter_b: &str) {
        self.opponents
            .entry(fighter_a.to_string())
            .or_default()
            .insert(fighter_b.to_string());
        self.opponents
            .entry(fighter_b.to_string())
            .or_default()
            .insert(fighter_a.to_string());
    }

    fn degree_centrality(&self) -> Vec<(&str, usize, f64)> {
        let fighter_count = self.opponents.len();
        self.opponents
            .iter()
            .map(|(fighter, opponents)| {
                let centrality = if fighter_count > 1 {
                    opponents.len() as f64 / (fighter_count - 1) as f64
                } else {
                    0.0
                };
                (fighter.as_str(), opponents.len(), centrality)
            })
            .collect()
    }
}

fn print_usage() {
    println!("Usage: graph-centrality-ufc <bouts.csv>");
    println!("CSV format: one bout per line as Fighter A,Fighter B");
    println!("An optional first-line header of fighter1,fighter2 is accepted.");
}

fn run() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        print_usage();
        return Ok(());
    };

    if path == "--help" || path == "-h" {
        print_usage();
        return Ok(());
    }
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "provide one bouts CSV file",
        ));
    }

    let graph = FightGraph::from_reader(BufReader::new(File::open(path)?))?;
    if graph.opponents.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the bouts file contains no fights",
        ));
    }

    let mut rankings = graph.degree_centrality();
    rankings.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(b.0)));

    println!("UFC matchup network — degree centrality");
    println!("Rank\tFighter\tUnique opponents\tCentrality");
    for (rank, (fighter, opponent_count, centrality)) in rankings.iter().enumerate() {
        println!(
            "{}\t{}\t{}\t{:.3}",
            rank + 1,
            fighter,
            opponent_count,
            centrality
        );
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::FightGraph;
    use std::io::Cursor;

    #[test]
    fn degree_centrality_counts_unique_opponents() {
        let graph = FightGraph::from_reader(Cursor::new(
            "fighter1,fighter2\nFighter A,Fighter B\nFighter A,Fighter B\nFighter B,Fighter C\n",
        ))
        .unwrap();
        let rankings = graph.degree_centrality();

        let fighter_a = rankings
            .iter()
            .find(|(fighter, _, _)| *fighter == "Fighter A")
            .unwrap();
        assert_eq!(fighter_a.1, 1);
        assert_eq!(fighter_a.2, 0.5);
    }

    #[test]
    fn rejects_self_bouts() {
        let error = FightGraph::from_reader(Cursor::new("Fighter A,Fighter A\n")).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("cannot be matched against themself")
        );
    }
}
