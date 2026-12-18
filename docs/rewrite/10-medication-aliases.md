> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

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

## Correcting a name, and what happens to its spellings

A curator types a wrong name on the first day, so a name has to be fixable. `PATCH
/api/medications/{master_medication}` renames a master and, when the curator corrects that too, its
form.

**The spellings stay.** An alias points at the master by id, not by name, so a rename moves nothing:
the shop keeps every spelling it already taught the system, and the corrected name is what the
matching row will show once names resolve through the alias table. That is the whole reason a rename
is safe where a re-create is not - re-creating a master would leave its aliases orphaned or force
them to be retyped.

**A rename that would make one string mean two medications is refused, not merged.** Two cases, both
`409`:
- the new name is already another master's name;
- the new name is a spelling attached to a *different* master.

Renaming a master to one of its *own* spellings is allowed: that string still means exactly one
medication.

**What is not built, but is now decided:** promoting a spelling to be the master's canonical name in
one click. Rename already covers it by typing, so this is convenience rather than a gap. The rule when
it is built (Sabry's ruling, 17 December): **remove the alias row when it is identical to the new
name, and keep it when it differs in any way** - a different form, different spacing, a different
string. The reason is that the master's own name already resolves, so an identical alias row means
the same string exists twice with two meanings and the unique-spelling index would be answering two
different questions at once. Anything not identical is still doing work and stays.
