# Medication aliases: what the unique spelling buys, and what it costs

## The rule

`medication_aliases.alias` is unique across the whole table, and each alias cascades from exactly one
master medication. So a spelling belongs to one medication, and only one.

That is the property matching needs. If "اوجمنتين" could point at two masters, a match built on it
would be a match nobody could trust, and the row could not say which medication it meant.

## What it costs, and what the curator does

Two medications can legitimately share a colloquial spelling - a brand sold in two strengths, or two
products a shop's customers call the same thing. The second person to curate that spelling gets
`409` and cannot attach it.

**The instruction for that person: use a more specific spelling.** The alias is the words as they
appear in the posts, so `اوجمنتين 1جم` and `اوجمنتين 625مج` are two aliases that point at two
masters, and both are spellings a post might really use. Reach for the strength, the form or the
pack size before reaching for a new master.

**What the design cannot express:** one identical string pointing at two medications at once. There
is no "pick by context" today, and inventing one means the matcher has to choose, which is the
ambiguity this rule exists to remove.

Whether to lift it is a product decision, not an engineering one: it would mean aliases become
many-to-many and every match would have to carry the reason it chose one medication over the other.
Until someone decides that, `409` means "this spelling is taken - be more specific".
