use std::{collections::HashMap, fs};
fn main() {
    let content = fs::read_to_string("./input.txt").expect("Wasn't able to read the file");
    let v: Vec<&str> = content.split("\n").collect();
    let mut counts: HashMap<i64, i64> = HashMap::new();
    let mut i = 0;

    while v[i] != "" {
        let j: i64 = v[i].to_string().parse().expect("couldn't parse");
        match counts.get_mut(&j) {
            Some(count) => *count += 1,
            None => {
                counts.insert(j, 1);
            }
        }
        i += 1;
    }

    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();

    pairs.sort_by_key(|(_k, count)| *count);

    let n1 = pairs[pairs.len() - 1].0;
    let n2 = pairs[pairs.len() - 2].0;
    let n3 = pairs[pairs.len() - 3].0;

    let res = n1 * n2 * n3;

    println!("result of {n1} * {n2}  * {n3} is {res}");
}
