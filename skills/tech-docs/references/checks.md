# Checks: technical docs

A check finds a problem an engineer would actually hit; it is not a style score. Report a finding only when you can say what the reader suffers ("deploys with a unit file systemd never loads"). No harm nameable, no finding. Numbers are hints of where to look, never pass/fail lines.

Work through the levels in order; fix level 1 first. Report grouped by level:

```
| Where (file:line) | Problem | What the reader suffers | Fix |
```

## Level 1: Wrong or harmful

The reader builds, deploys or decides on something false.

1. **Docs disagree with the code** (options, defaults, ports, endpoints, states, error codes, behaviour, dependencies). *Find:* open the code, config or schema behind every concrete claim; read, do not infer from names. Also the reverse: important options or endpoints in code that no doc mentions. *Fix:* correct the doc; unsure which side is right, report both.
2. **How-to does not work:** missing step, path never created, wrong file name or location, command that fails when pasted, wrong working directory. *Find:* run it on a clean checkout or machine, or walk it literally; say which you could not run. *Fix:* add or correct the step.
3. **Unsafe instruction:** secrets on the command line or in examples, security disabled to make it work, ports or permissions wider than needed. *Fix:* a safe alternative, or state the risk.
4. **Security silence:** what is protected and what is not goes unsaid (auth scope, trust boundaries, data at rest), so the reader assumes protection that is not there. *Fix:* state the limits plainly.
5. **Contradiction** between pages, or between technical and user docs, on names, counts, paths, status codes. *Fix:* settle it against the code.
6. **Broken links and anchors.** *Find:* build the site with broken-link errors on, if the generator supports it. *Fix:* repair.

## Level 2: Cannot use or cannot find

The information exists but the reader cannot act on it or reach it.

7. **Assumes what the reader lacks:** an undefined term or acronym, a missing prerequisite, a step skipped as obvious, a reason never given, a tone written for the author's peers when the reader is new. *Find:* read it as the named reader; list what it assumes. *Fix:* define, link or state it.
8. **Page mixes needs:** steps buried in an explanation, rationale inside a reference table, a tutorial that stops to list every option. *Fix:* split by page type and link.
9. **First sentence says nothing:** the opening does not say what the page or component is, does and covers. *Fix:* one sentence: what, does, scope.
10. **Reference entry incomplete:** missing type, unit, default, required or not, allowed values, behaviour on bad input; the reader reads the code anyway. *Fix:* add the fields.
11. **Example cannot run or has no output:** pseudo-code presented as real code, missing imports or setup, no expected result. *Fix:* a minimal runnable example with its output.
12. **How-to without a check or failure modes:** the reader cannot tell it worked or what to do when it did not. *Fix:* expected output after state changes; symptom, cause, fix after the steps.
13. **Component page missing a section** of the project's template (or the skeleton in `page-templates.md`) with no stated reason. *Fix:* add it or write "not applicable: …".
14. **Decision without a record:** an important choice (storage, protocol, framework, security model) explained nowhere, or inside another page where it gets edited away. *Fix:* a linked decision record.
15. **No first success:** a system integrators call or install has no page that takes them to a working result in minutes, so they read the whole reference to start. *Fix:* a quickstart with the expected output.
16. **Cannot find it:** headings not what a reader would search, a section that only makes sense after the ones before it, the point buried at the end of a paragraph, index pages as bare link lists, no path from overview to detail. *Fix:* rename, one line per link, add the route.

## Level 3: Will go stale or is hard to read

Fine today; misleading after the next change, or slower than needed.

17. **Volatile identifiers in explanations:** file names, function names, constants, line numbers in prose or folder trees break silently on refactor. Exception: the function a design page mirrors. *Fix:* describe the behaviour or responsibility; link the source for exact names.
18. **Copied volatile values:** full config samples, schemas or version lists pasted, not linked. *Fix:* link the source of truth or generate.
19. **Unpinned versions:** "latest", "newest release", unversioned image tags. *Fix:* pin.
20. **Page date missing or stale:** `verified:` at the end in repo docs; in a docs site the generator's last-update field, shown on the page (a `verified:` line there, or the display left off, is a finding). Only if the project dates its pages; otherwise propose it once in the report, do not flag every page.
21. **One thing, several names,** or prose words in another language where the doc language has a normal term. *Fix:* glossary term everywhere; foreign words only for code, protocols, product names and established terms.
22. **Sentence read twice:** several ideas, chains of asides, nested clauses. Long sentences are where to look, but length alone is not the problem. *Fix:* one idea per sentence.
23. **Diagram answers no single question:** mixes structure and flow, too many boxes, or replaces the sentence stating the point. *Fix:* one question per diagram, named in the caption; split.
24. **Same content repeated** across pages, or a site page that copies a repo's docs instead of linking them. *Fix:* one place, linked.
25. **Filler and hedging:** "simply", "just", "it is important to note", marketing adjectives, sentences that tell the reader nothing to act on, in any language. *Fix:* delete.
26. **Docs checked by hand only:** no broken-link check, no prose linter, code samples never run in CI. *Fix:* add the link check and the samples to the build, a prose linter (Vale, markdownlint) if the project wants one.
27. **No owner:** nobody answers for a component or an area of the docs, so nobody updates it. *Fix:* name the team or person in the component page or the section index.
