#!/usr/bin/env node
// UserPromptSubmit, PreToolUse(Write|Edit) and SessionStart: inject the rules of a docs skill, once per session.
//
// Three skills can be injected. Each is a block in SKILLS below with its own terms; the order of the blocks
// is the order of the check, and the last one is the default.
//   1. readme       the README of a project
//   2. user-manual  documentation for the end users of a product
//   3. tech-docs    documentation for developers and operators (default)

const fs = require('fs');
const os = require('os');
const path = require('path');

const MAX_CONTEXT = 10000; // the hook output is capped here
const LETTER = '[\\p{L}\\p{N}_]';

// ## 1. WHEN THE HOOK FIRES ##
// A prompt fires it when it holds one of WORDS (whole word) or STEMS (anywhere in a word); a written file
// fires it when its extension is in FILES and its name is not in NOT_DOCS. All regex alternatives, case-insensitive.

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
  frontmatter: /^---\n[\s\S]*?\n---\n/,
};
const skills = SKILLS.map((skill) => ({ name: skill.name, match: skill.terms && new RegExp(skill.terms.join('|'), 'iu') }));

// ## 3. INPUT AND SKILL BODY ##

function readInput() {
  try {
    return JSON.parse(fs.readFileSync(0, 'utf8').replace(/^\uFEFF/, ''));
  } catch (error) {
    process.stderr.write(`old-man docs-rules: unreadable input: ${error.message}\n`);
    return {};
  }
}

function pickSkill(text) {
  const found = skills.find((skill) => skill.match && skill.match.test(text));
  return found ? found.name : skills.find((skill) => !skill.match).name;
}

function skillBody(skill, max) {
  const file = path.join(path.resolve(__dirname, '..'), 'skills', skill, 'SKILL.md');
  const body = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n').replace(re.frontmatter, '');
  if (body.length <= max) return body;
  const note = `\n\n[cut at the hook limit: read ${file} for the rest]`;
  return body.slice(0, max - note.length) + note;
}

function wanted(input) {
  if (input.hook_event_name === 'UserPromptSubmit') {
    const prompt = input.prompt || '';
    return { text: prompt, fires: re.trigger.test(prompt) };
  }
  const file = path.basename((input.tool_input && input.tool_input.file_path) || '');
  const isDoc = re.file.test(file) && !re.notDocs.test(file);
  return { text: file, fires: input.hook_event_name === 'PreToolUse' && isDoc };
}

// ## 4. ONCE PER SESSION ##
// The first docs task of a session claims its marker; a task that finds it taken stays silent.

function claim(marker) {
  fs.mkdirSync(path.dirname(marker), { recursive: true });
  try {
    fs.writeFileSync(marker, '', { flag: 'wx' });
    return true;
  } catch (error) {
    if (error.code === 'EEXIST') return false;
    throw error;
  }
}

// ## 5. MAIN ##

function main() {
  const input = readInput();
  const session = String(input.session_id || 'none').replace(/[^\w-]/g, '_');
  const markers = path.join(os.tmpdir(), `old-man-docs-${session}`);
  const { text, fires } = wanted(input);

  // After a compaction or a /clear the rules are gone from the context: the next docs task injects them again.
  if (input.hook_event_name === 'SessionStart' && (input.source === 'compact' || input.source === 'clear')) {
    fs.rmSync(markers, { recursive: true, force: true });
  }
  if (!fires) return;

  const skill = pickSkill(text);
  const marker = path.join(markers, skill);
  if (fs.existsSync(marker)) return;

  const intro = `DOCS TASK. Rules of skills/${skill}, apply them to every documentation page you write or edit:\n\n`;
  const context = intro + skillBody(skill, MAX_CONTEXT - intro.length);
  if (claim(marker)) {
    process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: input.hook_event_name, additionalContext: context } }));
  }
}

try {
  main();
} catch (error) {
  process.stderr.write(`old-man docs-rules: ${error.message}\n`);
}
