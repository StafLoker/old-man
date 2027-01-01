#!/usr/bin/env node
// UserPromptSubmit, PreToolUse(Write|Edit) and SessionStart: inject the rules of one docs skill, once per session.
//
// Three skills can be injected. Each is a block in SKILLS below with its own terms; the order of the blocks
// is the order of the check, and the last one is the default.
//   1. readme       the README of a project
//   2. user-manual  documentation for the end users of a product
//   3. tech-docs    documentation for developers and operators (default)

const path = require('path');
const inject = require('./inject');

const LETTER = '[\\p{L}\\p{N}_]';

// ## 1. DOCS TASKS ##
// A prompt is one when it holds one of WORDS (whole word) or STEMS (anywhere in a word); a written file
// is one when its extension is in FILES and its name is not in NOT_DOCS. All regex alternatives, case-insensitive.

const WORDS = ['docs?', 'readme', 'wiki', 'faq', 'how-?tos?', 'guides?', 'manuals?', 'manuales', 'gu[ií]as?', 'help', 'ayuda', 'ридми', 'мануал', 'доки', 'гайды?'];
const STEMS = ['document', 'instruc', 'tutorial', 'troubleshoot', 'docstring', 'руководств', 'инструкц', 'справк', 'туториал', 'документ'];
const FILES = ['md', 'mdx'];
// Markdown files that other skills own: their rules are not the rules of a documentation page.
const NOT_DOCS = ['CHANGELOG', 'WHATS_NEW', 'INIT_PLAN', 'SKILL'];

// ## 2. WHICH SKILL ##
// The first block whose terms appear in the prompt (or in the file name) wins. `terms: null` is the default.

const SKILLS = [
  // ---- 1. readme ----
  { name: 'readme', terms: ['readme', 'ридми'] },
  // ---- 2. user-manual ----
  { name: 'user-manual', terms: ['user[- ]?(manual|guide)', 'end[- ]?users?', 'manual de usuario', 'gu[ií]a de usuario', 'usuario final', 'quick ?start', 'руководство пользователя'] },
  // ---- 3. tech-docs (default) ----
  { name: 'tech-docs', terms: null },
];

const re = {
  trigger: new RegExp(`(?<!${LETTER})(${WORDS.join('|')})(?!${LETTER})|${STEMS.join('|')}`, 'iu'),
  file: new RegExp(`\\.(${FILES.join('|')})$`, 'i'),
  notDocs: new RegExp(`^(${NOT_DOCS.join('|')})\\.`, 'i'),
};
const skills = SKILLS.map((skill) => ({ name: skill.name, match: skill.terms && new RegExp(skill.terms.join('|'), 'iu') }));

function docsSkill(text) {
  const found = skills.find((skill) => skill.match && skill.match.test(text));
  return found ? found.name : skills.find((skill) => !skill.match).name;
}

function wanted(input) {
  if (input.hook_event_name === 'UserPromptSubmit') {
    const prompt = input.prompt || '';
    return re.trigger.test(prompt) ? [docsSkill(prompt)] : [];
  }
  const file = path.basename((input.tool_input && input.tool_input.file_path) || '');
  const isDoc = re.file.test(file) && !re.notDocs.test(file);
  return input.hook_event_name === 'PreToolUse' && isDoc ? [docsSkill(file)] : [];
}

inject(
  'docs',
  wanted,
  (skill) => `DOCS TASK. Rules of skills/${skill}, apply them to every documentation page you write or edit:\n\n`,
);
