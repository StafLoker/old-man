# Tests for non-critical and personal projects

Write the minimum tests the project needs. Where a failure hurts no one and costs no real money, reading the code and using the app already check most of the logic; a large suite costs time on every run and mostly repeats itself. A critical system (money, health, safety) needs more and decides how much on its own.

A test answers one question: **do the main logic and the errors we meant to handle still work, and did nothing break in between?**

## What to test

1. **The project's own rules:** decisions nobody else made for the code: who may do what, what a value must look like, how a total is computed.
2. **Security:** permissions, ownership, injection, data loss. Using the app does not reveal a mistake here.
3. **The errors the code means to handle:** each differentiated error has one test showing it comes out in the case it was written for.

## What not to test

- The framework, the database or a library: they have their own tests.
- A plain create-then-get round trip.
- A component that only forwards its inputs.
- The same rule twice at two levels: a unit test covers it, the HTTP test does not repeat it.
- Every combination of a rule: a few cases showing its edges are enough.

## How

- One plain test per case, named `Type_Method_Case` (in the language's casing), a body that reads in order: set up, act, check. No input tables or loops that hide which case failed.
- The real dependency when it exists and works. A fake only at the edge (network, clock, filesystem), written against the contract the code uses. No mock whose only job is to prove a method was called.
- Three kinds, each in its own folder under `tests/`, through the public API:
  - `unit/`: one function or module on its own; the most numerous.
  - `integration/`: several layers of the program together on the real path (request, service, database); few, one per area, enough to show the parts connect.
  - `e2e/`: the whole program from the outside (the real binary, server or interface); the fewest, one or two for the main flow.
  Mirror the module's name inside each folder. This holds in every language, Go and Rust included: tests go in `tests/`, not beside the code. Test through the public API, which exercises the private functions it calls; a private function gets a test of its own, in its file, only when no public path reaches it well, and that is rare.
- The whole suite runs in seconds; a test that slows it must earn its place.
- A test that fails for a reason other than a bug in the code is fixed or deleted.
