use std::fmt::Write;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = rune_clash::book()?;
    let mut text = String::from(
        "# Move tables\n\nAll times are in frames at 60 ticks per second. Weapon speed adjusts startup.\n\n| Move | Startup | Active | Recovery | Power | Stamina |\n|---|---:|---:|---:|---:|---:|\n",
    );
    for m in &b.moves {
        writeln!(
            &mut text,
            "| {} | {} | {} | {} | {} | {} |",
            m.0, m.1, m.2, m.3, m.4, m.5
        )?
    }
    text.push_str("\n## Weapons\n\n| Weapon | Reach | Power % | Startup change | Super |\n|---|---:|---:|---:|---|\n");
    for w in &b.weapons {
        writeln!(
            &mut text,
            "| {} | {} | {} | {} | {} |",
            w.0, w.1, w.2, w.3, w.4
        )?
    }
    text.push_str("\n## Cards\n\n");
    for (i, id) in rune_clash::CARDS.iter().enumerate() {
        writeln!(
            &mut text,
            "- {}{} · {}",
            if i >= 8 { "Shift, then " } else { "" },
            i % 8 + 1,
            b.moves[*id].0
        )?
    }
    std::fs::write("docs/src/reference.md", text)?;
    Ok(())
}
