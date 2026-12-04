use anyhow::Result;

pub fn parse(_filename: Option<String>, content: &[u8]) -> Result<Vec<&[u8]>> {
    let mut v = content.split(|b| *b == b'\n').collect::<Vec<_>>();
    if v.last().is_some_and(|s| s.is_empty()) {
        v.pop();
    }
    Ok(v)
}

pub fn parse_part2(_filename: Option<String>, content: &[u8]) -> Result<Vec<u8>> {
    let mut v = Vec::from(content);
    v.extract_if(0.., |b| *b == b'\n').for_each(drop);
    Ok(v)
}
