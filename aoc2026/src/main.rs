fn main() {
    let input = r#"57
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
76"#;
    let lines: Vec<i32> = input.lines().map(|line| line.parse().unwrap()).collect();
    let countids = lines.iter().fold(HashMap::new(), |mut map, &s| {
    *map.entry(s).or_insert(0) += 1;
    map
});
    let max_count_filter = countids.sort_by_values().take(3).keys().cloned().collect::<Vec<_>>();
    println!("{:?}", max_count_filter);
}
