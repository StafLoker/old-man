# Outline of a model-development notebook

The cell sequence of a complete model-development notebook. Replace the placeholders; keep the order.

```
[md]   <logo>  **Program** · Course · Year · Authors
       Project: **<what the work is, in one line>**
       Prerequisite notebook; inspired by [paper or article](link)

[md]   # Problem
       ## Motivation        why it matters, who benefits, what it costs today
       ## What we want      the question and the expected result
       (a Mermaid diagram of the whole idea)

[md]   # 1. Setup
       ## 1.1 Imports
[code] # !pip install -q <libraries>
       imports, grouped: standard library, third party, the project's own (tools/)

[md]   ## 1.2 Configuration
       What each group of values means, in one line each.
[code] platform detection (IN_COLAB / IN_KAGGLE / local) -> DATA and RESULTS paths
       CONFIG = { 'model_name', 'dataset', 'preprocessing', 'model', 'training',
                  'test', 'seed' }      every key commented; values for every stage

[md]   # Stage N: <title>
       What this stage does and what exists when it ends.
       | Sub-stage | What is trained |

[md]   # 2. Dataset
       ## 2.1 Download      "already downloaded, skipped" when it is there
[code] download if missing; list files; load one sample
[md]   ## 2.2 Look at the data   examples with labels drawn, the distribution
[code] plots
[md]   ## 2.3 Preprocessing   why, and the pipeline in order (a Mermaid flowchart)
[code] preprocess once, save, print how many; before / after side by side

[md]   # 3. Split
       train / validation / test: what each is for, how it is split and why
[code] split; show the count per set (a table or a bar chart)

[md]   # 4. Model
       ## 4.1 Structure     the architecture as a Mermaid diagram; what is frozen or trained
[code] load the model; print or draw its structure
[md]   ## 4.2 Hyperparameters  each value of CONFIG['model'] with the reason for it

[md]   # 5. Training
[code] train (values from CONFIG); save the run to results/<model>
[md]   ## 5.1 Evolution       how to read the curves
[code] loss and metric per epoch; samples as training advances

[md]   # 6. Evaluation
       The shared evaluator and the metrics it returns (a table).
       ## 6.1 Evaluation class   DO NOT MODIFY
[code] the evaluator, identical in every notebook
[md]   ## 6.2 Results
[code] predictions -> evaluator; save CSV; confusion matrix; metrics; predictions on images

[md]   # 7. Conclusion
       | Run | metric 1 | metric 2 | ... |   best in bold
       What the table means and what to try next.
```

## An experiment notebook

A notebook testing one change from another keeps the skeleton and changes only what the experiment changes. The stage header says what differs ("same fine-tuning as sub-stage 0, plus augmentation and preprocessing"); the conclusion adds a row to the comparison.

## A small notebook (one model, one dataset)

```
[md]   # Title
       One line: what is trained. **Prerequisites**: the notebook to run first.
       Inspired by [paper or article](link).
[md]   ## Imports and configuration     all of them, first
[md]   ## Define the model          the class, in one cell
[md]   ## Load the dataset          print rows, columns, the distribution, a sample
[md]   ## Train                     one sub-section per model
[md]   ## Save the models
[md]   ## Evaluation
       ### Test cases              a list with the expected result
       ### Run the tests           a table: text, scores, expected, got, ✅/❌; the accuracy
[md]   ## Download the models (for Colab)
```
