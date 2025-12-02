use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

use std::collections::HashMap;

// Instructions: https://1brc.dev/#%F0%9F%92%AA-the-challenge
//
// Row format:
// Hamburg;12.0
// Program should print the min, mean, and max values per station, alphabetically ordered.

struct Stat {
    vals: Vec<f32>,
}

pub fn onebrc() {
    let f = File::open("input.txt").expect("file open should work");
    // let file_size = f.metadata().expect("valid metadata").len();
    // let workers = 8;
    // let chunk_size = file_size / workers;
    // // Align chunks with newlines

    let mut reader = BufReader::new(f);

    let mut station_data: HashMap<String, Stat> = HashMap::new();

    let mut count = 0;
    let mut bz = 1usize;

    // println!("name;min;mean;max");

    while bz > 0 {
        let mut line = String::new();
        // TODO: parallelize
        //
        //   Idea: split the file into chunks, and process each chunk in parallel
        //   e.g try 10 chunks by splitting the file into 10 equal parts.
        //   Parts should align with a new line separator to make sure they're well-formed.
        //
        //   What to do with HashMap? Would need to be thread-safe.
        //   Or we could combine them later?
        bz = reader.read_line(&mut line).expect("read line should work");

        let (station, temp) = line.split_once(";").expect("line is well-formed");

        let itemp: f32 = temp.trim_end().parse().expect("should be float");
        if let Some(stat) = station_data.get_mut(station) {
            stat.vals.push(itemp)
        } else {
            let vals = vec![itemp];
            station_data.insert(station.to_string(), Stat { vals });
        }
        count += 1;
        // if count % 100 == 0 {
        //     println!("Processed {count} rows...");
        //     println!("Processed {} unique stations...", station_data.keys().len());
        // }
        if count == 10_00 {
            break;
        }
    }

    // final stats
    let mut names: Vec<String> = station_data.keys().cloned().collect();
    names.sort();
    for name in names {
        let stat = station_data.get(&name).expect("must be data");

        let min = stat
            .vals
            .iter()
            .copied()
            .fold(f32::INFINITY, |acc, x| acc.min(x));
        let max = stat
            .vals
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, |acc, x| acc.max(x));
        let mean: f32 = stat
            .vals
            .iter()
            .copied()
            .reduce(|acc, x| acc + x)
            .expect("should be float") / stat.vals.len() as f32;

        println!("{name};{min};{mean};{max}");
    }
}
