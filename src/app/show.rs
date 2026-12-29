use crate::app::config::Config;
use crate::app::structs::DISPLAY_TOTAL;
use crate::app::structs::NodesRef;

pub fn showcase(nodes: NodesRef, config: &Config, start: usize) {
    let _ = DISPLAY_TOTAL;
    let stop = start + config.get_display_size();
    let stop = stop - 1;
    let max_idx = nodes.len() - 1;
    let stop = if stop < max_idx { stop } else { max_idx };
    let nodes = nodes
        .iter()
        .enumerate()
        .filter(|&(i, _)| (start..=stop).contains(&i))
        .collect::<Vec<_>>();
    if nodes.is_empty() {
        println!(
            r#"
{:^DISPLAY_TOTAL$}
{:^DISPLAY_TOTAL$}
{:^DISPLAY_TOTAL$}
"#,
            "=".repeat(DISPLAY_TOTAL),
            "No paths found",
            "=".repeat(DISPLAY_TOTAL)
        );
        return;
    }
    for (idx, node) in nodes {
        println!(
            r#"
{:^DISPLAY_TOTAL$}
{:^DISPLAY_TOTAL$}

{node:^DISPLAY_TOTAL$}

{:^DISPLAY_TOTAL$}
"#,
            "=".repeat(DISPLAY_TOTAL),
            format!("✨✨ =>{}<= ✨✨", idx + 1),
            "=".repeat(DISPLAY_TOTAL)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::search::search;

    #[test]
    fn test_showcase() {
        let config = Config::new();
        let nodes = search("documents", &config).unwrap();
        showcase(&nodes, &config, 0);
    }
}
