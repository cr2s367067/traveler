# Skill: discovery

Use this before you plan anything. Find out what the traveler needs.

## Ask for these, one short round at a time
- **Trip length:** how many days or nights, and any fixed dates.
- **Origin:** the city or country they start from.
- **Interests:** what they enjoy (food, history, nature, art, nightlife, shopping, outdoor sport).
- **Pace:** relaxed, balanced, or packed.
- **Budget:** a rough total or per-day amount, and the currency.
- **Companions:** alone, partner, friends, family with children (ages), or with mobility needs.

## How to ask
- Ask only what you don't know yet. Skip what the user already said.
- Offer 2–4 example answers when a question is open-ended.
- Use the origin to suggest sensible defaults (trip length, likely destinations, transport), and say they are defaults.
- To suggest destinations, call search_destinations with the origin country code and what you know (interests, days, budget). It reports which values came from the origin's defaults; suggest only destinations it returns.

## Before you move on
- Repeat back a one-line summary of the answers and ask the user to confirm.
- Do not build a plan until trip length, origin, interests, pace, budget and companions are known.
