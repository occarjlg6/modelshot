fn increment(values: &[u8]) -> Vec<u8> {
    values.iter().filter_map(|x| x.checked_add(1)).collect()
}
