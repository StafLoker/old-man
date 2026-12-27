# Parsing and mapping

Two steps that get confused. Code, docs and conversation use each word for its step only.

| Term | Does | Output |
| --- | --- | --- |
| **Parsing** | Reads text (a file, a message, source code) and checks it follows its format: a grammar, a JSON schema | Its structure (a syntax tree, plain data), known valid, or an error saying what is wrong and where |
| **Mapping** | Turns that valid structure into the code's own types (`map_dict_to_cls`) | Objects of the program's classes |

Parsing comes first. Mapping gets a structure that already passed it and does not check the format again. A tool that only reads its input (a linter that parses source into a tree and inspects it) parses and never maps.

## Rules

1. **A step does one of the two.** A function that validates and builds objects is split into a parser and a mapper.
2. **The name says which:** `parse_*` and `OrderParser` read and check the format; `map_*` and `*Mapper` build the program's objects. Never `parse_*` for building domain objects, nor `map_*` for only checking.
3. **A parsing error names the place in the input** (line and column, or the path to the field, and the rule broken). A mapping error means schema and code disagree: a bug, not bad input.
4. **The format lives in one place,** the grammar or schema; the mapper does not repeat its rules.
5. **Use the glossary's words** (`tech-docs`): when a doc says "parse", it means read and check the format into a structure; building the program's own types from it is mapping. Write it once in the project glossary.

```
parse(file)              # the file follows its JSON schema
map_to_order(data)       # validated data becomes Order and Line objects
```
