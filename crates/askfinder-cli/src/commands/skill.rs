use std::fs;
use anyhow::{Context, Result};
use clap::ValueEnum;

const ASKFINDER_SKILL_PATH: &str = include_str!("../../../../askfinder/SKILL.md");

#[derive(Clone, Copy, ValueEnum)]
pub enum Target {
    Claude,
}

impl Target {
    fn skill_dir(self) -> &'static str { 
        match self {
            Target::Claude => ".claude/skills",
        }
    }
}

pub fn run(target: Target) -> Result<()> {
    let home = dirs::home_dir().context("Could not find the home directory")?;
    let dir = home.join(target.skill_dir()).join("askfinder");
    
    fs::create_dir_all(&dir).with_context(|| format!("Could not create {}", dir.display()))?;
    
    let file = dir.join("SKILL.md");
    fs::write(&file, ASKFINDER_SKILL_PATH).with_context(|| format!("Could not write {}", file.display()))?;
    
    println!("Skill installed: {}", file.display());
    Ok(())
} 

