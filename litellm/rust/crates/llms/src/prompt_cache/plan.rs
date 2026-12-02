//! Selects cache breakpoints that keep the provider's prompt rules valid.

use super::{
    format::CacheModel,
    lifetime::Lifetime,
    policy::Mark,
    prompt::{Prompt, Section},
    rules::{broken, remaining_breakpoints},
};

/// A breakpoint the plan keeps: the block of a section it goes on, the mark it writes and the
/// lifetime `model` gives that mark.
#[derive(Debug, PartialEq)]
pub(super) struct Placement<'p> {
    pub(super) section: Section,
    pub(super) block: usize,
    pub(super) mark: &'p Mark,
    pub(super) lifetime: Lifetime,
}

/// Each candidate, in the order the request format prefers them, is kept when the prompt with it
/// still holds every rule of `model`, so a prompt that already breaks one is sent as written. A
/// candidate is tried at the lifetime `model` gives its ask, the one that will be sent.
pub(super) fn plan<'p>(
    candidates: impl IntoIterator<Item = (Section, &'p Mark)>,
    mut prompt: Prompt<'_>,
    model: CacheModel,
) -> Vec<Placement<'p>> {
    let Some(mut remaining) = remaining_breakpoints(&prompt, model).filter(|room| *room > 0) else {
        return Vec::new();
    };
    let offered = model.limits.lifetimes;
    let mut candidates = candidates.into_iter();
    let mut placements = Vec::new();
    while remaining > 0 {
        let Some((section, mark)) = candidates.next() else {
            break;
        };
        let lifetime = mark
            .asked
            .map_or(offered.default, |asked| offered.covering(asked));
        if let Some((next, block)) = prompt.with_breakpoint(section, lifetime)
            && broken(&next, model).next().is_none()
        {
            placements.push(Placement {
                section,
                block,
                mark,
                lifetime,
            });
            prompt = next;
            remaining -= 1;
        }
    }
    placements
}
