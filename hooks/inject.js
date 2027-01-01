// What the rule hooks share: read the hook input, inject each wanted skill once per session, write the output.

const fs = require('fs');
const os = require('os');
const path = require('path');

const MAX_CONTEXT = 10000; // the output of one hook is capped here
const FRONTMATTER = /^---\n[\s\S]*?\n---\n/;

function readInput() {
  try {
    return JSON.parse(fs.readFileSync(0, 'utf8').replace(/^\uFEFF/, ''));
  } catch (error) {
    process.stderr.write(`old-man hooks: unreadable input: ${error.message}\n`);
    return {};
  }
}

function skillContext(skill, intro) {
  const dir = path.join(path.resolve(__dirname, '..'), 'skills', skill);
  const file = path.join(dir, 'SKILL.md');
  const body = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n').replace(FRONTMATTER, '');
  const context = intro(skill, dir) + body;
  if (context.length <= MAX_CONTEXT) return context;
  const note = `\n\n[cut at the hook limit: read ${file} for the rest]`;
  return context.slice(0, MAX_CONTEXT - note.length) + note;
}

// The first task of a session that needs a skill claims its marker; one that finds it taken stays silent.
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

function run(group, wanted, intro) {
  const input = readInput();
  const session = String(input.session_id || 'none').replace(/[^\w-]/g, '_');
  const markers = path.join(os.tmpdir(), `old-man-${group}-${session}`);
  const contexts = [];
  let length = 0;

  // After a compaction or a /clear the rules are gone from the context: the next task injects them again.
  if (input.hook_event_name === 'SessionStart' && (input.source === 'compact' || input.source === 'clear')) {
    fs.rmSync(markers, { recursive: true, force: true });
  }

  // A skill that does not fit under the cap is not claimed, so a later call injects it.
  for (const skill of wanted(input)) {
    const marker = path.join(markers, skill);
    if (!fs.existsSync(marker)) {
      const context = skillContext(skill, intro);
      if (length + context.length <= MAX_CONTEXT && claim(marker)) {
        contexts.push(context);
        length += context.length + 2;
      }
    }
  }

  if (contexts.length) {
    const output = { hookEventName: input.hook_event_name, additionalContext: contexts.join('\n\n') };
    process.stdout.write(JSON.stringify({ hookSpecificOutput: output }));
  }
}

// group: names the marker folder, so each hook clears only its own. wanted(input) returns skill names;
// intro(skill, dir) returns the line put before the rules of a skill.
module.exports = function inject(group, wanted, intro) {
  try {
    run(group, wanted, intro);
  } catch (error) {
    process.stderr.write(`old-man ${group}-rules: ${error.message}\n`);
  }
};
