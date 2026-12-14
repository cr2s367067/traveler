use std::str::FromStr;

use crate::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillName {
    Discovery,
    DeepDive,
    Itinerary,
    Review,
}

impl SkillName {
    pub const ALL: [SkillName; 4] = [
        SkillName::Discovery,
        SkillName::DeepDive,
        SkillName::Itinerary,
        SkillName::Review,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            SkillName::Discovery => "discovery",
            SkillName::DeepDive => "deep-dive",
            SkillName::Itinerary => "itinerary",
            SkillName::Review => "review",
        }
    }

    pub fn names() -> Vec<&'static str> {
        Self::ALL.iter().map(|s| s.as_str()).collect()
    }
}

impl FromStr for SkillName {
    type Err = CoreError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|s| s.as_str() == name)
            .ok_or_else(|| CoreError::UnknownSkill {
                name: name.to_owned(),
                valid: Self::names(),
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PromptKey {
    System,
    Skill(SkillName),
}

impl PromptKey {
    pub fn all() -> impl Iterator<Item = PromptKey> {
        std::iter::once(PromptKey::System).chain(SkillName::ALL.into_iter().map(PromptKey::Skill))
    }

    /// Path relative to the prompts folder. Built only from enum variants, so it can't escape the folder.
    pub fn rel_path(self) -> String {
        match self {
            PromptKey::System => "system.md".to_owned(),
            PromptKey::Skill(s) => format!("skills/{}.md", s.as_str()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_names_parse() {
        for s in SkillName::ALL {
            assert_eq!(s.as_str().parse::<SkillName>().unwrap(), s);
        }
    }

    #[test]
    fn other_names_are_unknown() {
        for bad in ["Review", "review ", "../system", "skills/review", ""] {
            assert!(matches!(
                bad.parse::<SkillName>(),
                Err(CoreError::UnknownSkill { .. })
            ));
        }
    }

    #[test]
    fn all_keeps_order() {
        assert_eq!(
            SkillName::names(),
            ["discovery", "deep-dive", "itinerary", "review"]
        );
    }

    #[test]
    fn paths_stay_inside_prompts() {
        let paths: Vec<_> = PromptKey::all().map(PromptKey::rel_path).collect();
        assert_eq!(
            paths,
            [
                "system.md",
                "skills/discovery.md",
                "skills/deep-dive.md",
                "skills/itinerary.md",
                "skills/review.md"
            ]
        );
    }
}
