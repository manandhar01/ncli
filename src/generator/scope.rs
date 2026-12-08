use anyhow::{bail, Result};

use crate::{
    generator::utility::{capitalize_first, prompt},
    project::{Project, Scope},
};

/// Choice meaning "every configured scope". `both` is accepted for
/// compatibility with the original business/user prompt.
pub const ALL: &str = "all";

/// Ask which scope(s) to generate for. Returns a scope name or [`ALL`].
/// With a single scope there is nothing to choose.
pub fn prompt_choice(project: &Project) -> Result<String> {
    let scopes = project.scopes();
    if let [only] = scopes {
        return Ok(only.name.clone());
    }

    let all_label = if scopes.len() == 2 { "Both" } else { "All" };
    let mut msg = String::from("Select entity type to generate:\n");
    for (i, scope) in scopes.iter().enumerate() {
        msg.push_str(&format!("{}) {} specific\n", i + 1, capitalize_first(&scope.name)));
    }
    msg.push_str(&format!("{}) {all_label} (default)\n", scopes.len() + 1));
    let numbers: Vec<String> = (1..=scopes.len() + 1).map(|n| n.to_string()).collect();
    msg.push_str(&format!("Enter choice ({}):", numbers.join("/")));

    let input = prompt(&msg)?;
    let picked = input
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| scopes.get(i));
    Ok(picked.map_or_else(|| ALL.to_string(), |s| s.name.clone()))
}

/// The scopes a choice from [`prompt_choice`] stands for.
pub fn resolve<'p>(project: &'p Project, choice: &str) -> Result<Vec<&'p Scope>> {
    if choice == ALL || choice == "both" {
        return Ok(project.scopes().iter().collect());
    }
    match project.scopes().iter().find(|s| s.name == choice) {
        Some(scope) => Ok(vec![scope]),
        None => bail!("Unknown scope `{choice}`"),
    }
}

/// Use `given` if set, otherwise prompt.
pub fn choose<'p>(project: &'p Project, given: Option<&str>) -> Result<Vec<&'p Scope>> {
    match given {
        Some(choice) if !choice.is_empty() => resolve(project, choice),
        _ => resolve(project, &prompt_choice(project)?),
    }
}
