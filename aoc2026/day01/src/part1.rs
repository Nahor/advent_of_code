use anyhow::Result;
use itertools::Itertools;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<u64> {
    let mut lines = parse(filename, content)?;

    lines.sort();

    let result = lines
        .chunk_by(|a, b| *a == *b)
        .map(|chunk| (chunk[0], chunk.len()))
        .sorted_by(|(_, count1), (_, count2)| count1.cmp(count2).reverse())
        .take(3)
        .map(|(v, _)| v)
        .product();

    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;

    // cspell:disable
    const INPUT_SAMPLE: &[u8] = br#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;
    // cspell:enable

    #[test]
    fn sample() {
        let input = &INPUT_SAMPLE[1..]; // remove leading \n

        assert_eq!(run(None, input).unwrap(), 186276);
    }

    // #[test]
    // fn compare_base() {
    //     assert_eq!(
    //         run(&INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part1::run(&INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     let input = common::read_input_u8!(None).unwrap();
    //     assert_eq!(run(&input).unwrap(), crate::part1::run(&input).unwrap());
    // }
}
