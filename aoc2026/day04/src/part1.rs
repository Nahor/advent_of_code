use anyhow::Result;

use crate::parse::parse;

pub fn run(filename: Option<String>, content: &[u8]) -> Result<usize> {
    let lines = parse(filename, content)?;
    process(lines)
}

pub fn process(lines: Vec<&[u8]>) -> Result<usize> {
    let result = lines
        .iter()
        .map(|s| {
            (1..=s.len())
                .find_map(|len| {
                    let res = s.chunks(len).try_fold(vec![b'?'; len], |mut inst, chunk| {
                        for (i, chunk_b) in chunk.iter().copied().enumerate() {
                            let acc_b = &mut inst[i];
                            if chunk_b == b'?' {
                                continue;
                            }
                            if *acc_b == b'?' {
                                *acc_b = chunk_b;
                                continue;
                            }
                            if *acc_b != chunk_b {
                                return Err(());
                            }
                        }
                        Ok(inst)
                    });
                    res.ok()
                })
                .expect(
                    &format!("couldn't find mapping for {}", String::from_utf8_lossy(s))
                        .to_string(),
                )
        })
        .map(|instruction| instruction.len())
        .sum();
    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(b"rgbrgbrgbr", 3)]
    #[case(b"?rv", 2)]
    #[case(b"o??v???y", 5)]
    #[case(b"??bg?v??", 4)]
    #[case(b"??b?????", 1)]
    #[case(b"???", 1)]
    #[case(&br#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#[1..],
        16
    )]
    fn sample(#[case] input: &[u8], #[case] expected: usize) {
        assert_eq!(run(None, input).unwrap(), expected);
    }

    // Commented out, since this only applies to alternative implementations
    // #[test]
    // fn compare_base() {
    //     // input sample matches
    //     assert_eq!(
    //         super::run(None, &INPUT_SAMPLE[1..]).unwrap(),
    //         crate::part1::run(None, &INPUT_SAMPLE[1..]).unwrap()
    //     );

    //     // personal sample matches
    //     let (filename, input) = common::read_input_u8!(None).unwrap();
    //     assert_eq!(
    //         super::run(filename.clone(), &input).unwrap(),
    //         crate::part1::run(filename, &input).unwrap()
    //     );
    // }
}
