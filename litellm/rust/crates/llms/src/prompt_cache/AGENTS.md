# rules

- This module places the breakpoints LiteLLM adds for a deployment's `cache_control_injection_points`. Each provider rule a placement could break is a `Rule` value, quoted from the docs below, and the planner keeps a candidate only when the prompt with it still holds every rule
- The core (`policy`, `prompt`, `plan`, `rules`, `format`) knows no request format. Each request format gets one module, like `messages.rs`, that reads its request into a `Prompt`, aims the `Policy` at it and writes the placements back
- A `Policy` keeps targets as the config wrote them. The request format resolves them, since an index counts that format's own messages and `role: system` means the system prompt on Messages but every system message on Chat Completions
- The provider serving the call picks the `MarkFormat`, which carries the `Rule`s its docs state. What a model allows, such as how many breakpoints it takes and whether its tools take one, is `CacheLimits` read from its cost map entry, never from its name. Messages requests carry `cache_control` whichever provider serves them. A provider that only caches automatically takes no planner call
- A cache lifetime is a `Lifetime`, declared shortest first, so its derived order carries both `LongerTtlFirst` and `Lifetimes::covering`. No duration is stored, since every lifetime needs an exact wire spelling and a price key. The cost crate's `CacheTtl` keys a price and stays a separate type
- A deployment's `ttl` asks for at least that long. The planner resolves each ask with `covering` against the `Lifetimes` in the model's `CacheLimits` before it tries the breakpoint, so the rules judge the lifetime that is sent. An hour becomes twelve on a row that offers thirty minutes and twelve hours, as Python's `responses_prompt_cache_breakpoint_for` sends it, and the default on a row that offers nothing that long
- Each request format keeps its own strict wire enum and converts at its edge. Reading is `From` its ttl into a `Lifetime` and always succeeds, writing is `TryFrom<Lifetime>` and fails where the format has no spelling. The Messages writer sends no `ttl` for a control that names none, and none at all on a row that offers its default alone, where Bedrock can refuse the field
- `CacheLimits::from` reads the lifetimes `cache_control` takes from the row's cache write prices: an hour where it prices `cache_creation_input_token_cost_above_1hr`, five minutes alone where it prices a write and no hour write, and both where it prices no write. What a row offers also depends on the route, since Azure rows price a twelve hour write that Python sends on Responses and never on Chat Completions. No format reads `_above_12hr` yet, so the first one that does decides how the route picks
- Rule and placement cases are inline `rstest` cases that name the date the docs were read
- A caller's breakpoint is never moved or removed, and a prompt with a part that does not parse is sent as written, since its breakpoints there are unknown

# references

- https://developers.openai.com/api/docs/guides/prompt-caching
- https://docs.aws.amazon.com/bedrock/latest/userguide/prompt-caching.html
- https://platform.claude.com/docs/en/build-with-claude/prompt-caching
