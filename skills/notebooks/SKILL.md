---
name: notebooks
description: >
  Writes Jupyter notebooks (.ipynb), in Python or any other kernel, that
  develop a model, an algorithm or an experiment with prose beside every step:
  problem, data, model, training, evaluation, conclusion, and results as
  plots. Use it to create, restructure, extend or clean up a notebook, or to
  turn a script or an experiment into one ("write a notebook", "Jupyter
  notebook", "Colab notebook"). Not for production code (old-man) nor
  documentation pages (tech-docs).
---

# Notebooks

A notebook is code that explains itself. It is saved to be read: someone who opens it, even without running it, follows what was done, why and what came out. The reader is the author in a month, a teammate, or whoever must understand the work.

The rules hold for any kernel (Python, R, Julia, ...). The examples and the tools named here are Python's, the first use; for another language, use its package manager, its module system and its way of writing the file.

Code only is a script with extra steps; prose only is a document. Write both in about equal measure: roughly one text cell per code cell.

## It stands on its own

The reader has only the notebook, not the application that will use its result.

- **No reference to the application's code** (file, function, path): write the rule, format or algorithm itself.
- **No local imports:** code comes from a package or a cell.
- **The project is named once,** in the header, with a link.
- **Data and weights are downloaded,** pinned to a version.

## Start from the question

The first cells say what the notebook answers: the problem, why it matters, and the question ("which of these two models detects occupied spaces better?"). With a question the conclusion can be right or wrong; without one the notebook collects output.

An experiment that changes one thing is its own notebook with the same skeleton, not a branch inside a long one: runs with the same cells in the same order compare cell by cell.

## Imports and configuration come first

After the title and the problem, the first code cells are the imports and the configuration. Nothing is imported or configured later, so a reader sees every input of the notebook in one place and changing a value needs no search.

- **One imports cell**, grouped: standard library, third party. A commented install line (Python: `# !pip install -q ...`) goes above it.
- **One `CONFIG` cell** holds every value the notebook depends on: model, dataset, paths, sizes, hyperparameters, thresholds, seed. A comment per key. The same cell detects where it runs (Colab, Kaggle, local) and sets the paths.
- A stage reads its values from `CONFIG` and explains them in text; it does not define them.

## Structure

1. **Header:** title, project or course, authors, the notebook to run first if any, a link to what inspired it.
2. **The problem:** motivation, what is wanted, what comes out, for a reader who does not know the project.
3. **Setup:** imports and configuration.
4. **Numbered stages** (`# 2. Dataset`, `# 4. Model`, `# 6. Evaluation`). A stage opens with what it does and what exists when it ends, with a table of sub-stages when there are several. Headings are phrases a reader scans for (`3.4 Check the split`).
5. **Conclusion:** a table comparing the runs, the best in bold, and what it means. It answers the opening question.

`references/structure.md` has the cell sequence of a complete notebook, a small one and an experiment.

## The voice

The notebook talks like a teacher working beside the reader.

- "We", present tense, and what the next cell does before it runs: "let's apply it".
- Headings that ask what the reader asks: "Why do we call `model.eval()`?".
- Short sentences and lists, one idea each. The key idea once, in bold or a quote block; bold marks what to remember.
- Say what is not needed: "no need to memorize the 1000 classes; the output is defined by the dataset".
- Start simple, then grow: one clear photo before complex scenes, the simplest model before the deep one, one sample before the dataset. Tie back to what came before.
- An analogy first for an abstract idea: "for us an image is a photograph; for the computer, a matrix of numbers".
- Plain words, no filler or marketing. Prose in the project's language; code, names and library calls in English.

## Text cells

- **Before a cell: what it does and what comes out. After it: how to read the result** (the axes, what a high value means), so the reader knows what to look at before the plot appears.
- **The why, not the call:** "the backbone is frozen because it already learned edges and textures; only the head learns our classes" teaches; "we set `freeze=11`" does not.
- **Where a value comes from:** "chosen with the augmentation notebook", "agreed range 5-10 %". A number tied to its reason is not changed blindly.
- **Tables for facts with a shape:** sub-stages, what a function returns, techniques tried, the comparison of runs.
- Formulas in LaTeX; shapes, names and parameters in code font. Mark a shared piece that must not change (`DO NOT MODIFY`), such as the evaluator every model uses.

## Diagrams, images and plots

- **A Mermaid diagram for every structure** (architecture, data flow, pipeline, split), in a text cell *before* the code that builds it, so the code reads as an implementation of the picture:

  ````markdown
  ```mermaid
  flowchart LR
    img[Photo] --> prep[Preprocessing] --> det[Detector] --> out[Free / occupied]
  ```
  ````

  Mermaid is plain text: versioned, changed with a line, readable as source where a viewer does not draw it. One diagram, one idea (`flowchart` for flows, `sequenceDiagram` for who calls whom), short labels. JupyterLab draws it with no extension, ignores `themeCSS` and `fontFamily`, and skips a diagram whose `%%{init: ...}%%` options contain `{ } " ' \`.
- **Plots are for data:** curves, distributions, predictions. A diagram from a paper is linked or stored as a file with its source named, never pasted as base64 in a text cell.
- **Show the data first:** examples with labels drawn on them, the distribution, and a check that a conversion (to YOLO, to COCO) is right.
- **Show the training:** loss curves, the metric per epoch, samples as training advances.
- **Show the result:** confusion matrix, metrics, predictions drawn on test images; numbers alone hide the failures. Compare side by side (input and output, before and after) in one figure.
- Every figure has a title, labelled axes, a legend for several series, and a sentence after it saying what to see. Test cases go in a table with a verdict (`✅` / `❌`, expected and got, accuracy at the end).

## Code cells

- **Short, single-purpose:** one step, one cell, so the output beside it belongs to that step. Past about 60 lines it is two cells or a function.
- **Helpers are defined where first needed**, in their own cell, with a one-line docstring.
- **Code stays in the notebook,** also when another notebook has the same (a spelling rule, a dataset reader): a copy that can be read beats an import the reader does not have. Move it to a shared module only when the user asks.
- **Download only if missing,** and print "already downloaded, skipped", so a rerun does not repeat work.
- **Check the data right after loading:** shapes, counts, a sample, so a wrong path fails in the loading cell and not three cells later.
- **One structure for a run's products** (`results/<model>`: weights, metrics, plots), the same for every model, so the conclusion can compare them.

## Reproducibility

It runs top to bottom from a clean kernel, with no state from cells run out of order. The seed lives in `CONFIG`. A token comes from the environment or the platform's secret store, never from the notebook.

## Building the file

Write it with a library, not by editing the JSON. In Python that is `nbformat` (`new_notebook`, `new_markdown_cell`, `new_code_cell`, then `nbformat.validate` and `nbformat.write`). `new_code_cell` starts with no outputs, so the notebook shows nothing until it is run.

## Done when

- It runs from the top in a clean kernel (`jupyter nbconvert --to notebook --execute`) and the saved file shows its outputs, so it reads without running. A training of hours is not run by the agent: say so and what the reader should expect.
- Imports and `CONFIG` are only at the top, and no output is stale: no saved traceback, giant dump or secret.
- Read as someone without the repository: every term, rule and format is explained in the notebook.
- The file validates (Python: `nbformat.validate`), and the conclusion answers the opening question.
