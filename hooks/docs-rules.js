#!/usr/bin/env node
// UserPromptSubmit, PreToolUse(Write|Edit) and SessionStart: inject the rules of a docs skill, once per session.

const fs = require('fs');
const os = require('os');
const path = require('path');

// Regex alternatives, case-insensitive. A prompt fires the hook when it holds one of WORDS (whole word)
// or STEMS (anywhere in a word); a written file fires it when its extension is one of FILES.
const WORDS = ['docs?', 'readme', 'wiki', 'faq', 'how-?tos?', 'guides?', 'manuals?', 'manuales', 'gu[ií]as?', 'help', 'ayuda', 'ридми', 'мануал', 'доки', 'гайды?'];
const STEMS = ['document', 'instruc', 'tutorial', 'troubleshoot', 'docstring', 'руководств', 'инструкц', 'справк', 'туториал', 'документ'];
const FILES = ['md', 'mdx'];
// Which skill gets loaded: tech-docs by default, readme or user-manual when the text names them.
const README_TERMS = ['readme', 'ридми'];
const USER_MANUAL_TERMS = ['user[- ]?(manual|guide)', 'end[- ]?users?', 'manual de usuario', 'gu[ií]a de usuario', 'usuario final', 'quick ?start', 'руководство пользователя'];
const MAX_CONTEXT = 10000; // the hook output is capped here

const LETTER = '[\\p{L}\\p{N}_]';
const re = {
  trigger: new RegExp(`(?<!${LETTER})(${WORDS.join('|')})(?!${LETTER})|${STEMS.join('|')}`, 'iu'),
  file: new RegExp(`\\.(${FILES.join('|')})$`, 'i'),
  readme: new RegExp(README_TERMS.join('|'), 'iu'),
  manual: new RegExp(USER_MANUAL_TERMS.join('|'), 'iu'),
  frontmatter: /^---\n[\s\S]*?\n---\n/,
};

function readInput() {
  try {
    return JSON.parse(fs.readFileSync(0, 'utf8').replace(/^\uFEFF/, ''));
  } catch (error) {
    process.stderr.write(`old-man docs-rules: unreadable input: ${error.message}\n`);
    return {};
  }
}

function pickSkill(text) {
  if (re.readme.test(text)) return 'readme';
  if (re.manual.test(text)) return 'user-manual';
  return 'tech-docs';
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
  return { text: file, fires: input.hook_event_name === 'PreToolUse' && re.file.test(file) };
}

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

  const intro = `DOCS TASK. Rules of old-man:${skill}, apply them to every documentation page you write or edit:\n\n`;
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
