---

name: new-adr
description: Record an architecture or privacy decision as a numbered ADR in docs/adr, and link it from the docs sidebar.
---

# Write an ADR

1. Find the next number: `ls docs/adr/` (format `NNNN-kebab-title.md`).
2. Copy `docs/adr/template.md` to the new file and fill in Context, Decision,
   Consequences, Alternatives. Keep it under a page. Status starts `Proposed`.
3. If it changes what data is collected, stored or sent, also update
   `docs/privacy/data-inventory.md` and `scripts/privacy-check.sh`.
4. Add it to the ADR list in `docs/adr/index.md`.
5. Ask the human to accept it; set Status to `Accepted` only after they do.
