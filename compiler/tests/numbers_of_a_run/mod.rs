use std::ops::RangeInclusive;

const PROGRAMS: usize = 100;

pub fn seeds_in(
    value: Option<&str>,
    default: RangeInclusive<u32>,
) -> Result<RangeInclusive<u32>, String> {
    let Some(range) = value else {
        return Ok(default);
    };
    if let Some((first, last)) = range.split_once('-')
        && let (Ok(first), Ok(last)) = (first.parse::<u32>(), last.parse::<u32>())
        && format!("{first}-{last}") == range
        && first > 0
        && first <= last
    {
        return Ok(first..=last);
    }
    Err(format!(
        "OTK0_SEEDS is no range of seeds like 301-320: `{range}`"
    ))
}

pub fn programs_in(value: Option<&str>) -> Result<usize, String> {
    let Some(number) = value else {
        return Ok(PROGRAMS);
    };
    if let Ok(programs) = number.parse::<usize>()
        && programs.to_string() == number
        && programs > 0
    {
        return Ok(programs);
    }
    Err(format!(
        "OTK0_PROGRAMS is no number of programs like 400: `{number}`"
    ))
}
