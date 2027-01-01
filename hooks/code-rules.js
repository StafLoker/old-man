#!/usr/bin/env node
// UserPromptSubmit, PreToolUse(Write|Edit) and SessionStart: inject the rules of every convention skill a
// code task touches (project-conventions, backend-conventions, ui-ux), each once per session.

const path = require('path');
const inject = require('./inject');

// ## WHICH SKILLS ##
// A prompt gets a skill when its `prompt` terms appear; a written source file when its path or new text
// matches `file` or `text`. `file: /./` is every source file.

const SOURCE = /\.(c|h|cc|cpp|hpp|go|rs|py|kt|java|swift|dart|rb|php|cs|[cm]?[jt]sx?|vue|svelte|html)$/i;

const CONVENTIONS = [
  {
    name: 'project-conventions',
    prompt: /\b(implement|logging|tests?|commit|changelog|pars(e|ing)|mapping)\b|implementa|реализу/iu,
    file: /./,
  },
  {
    name: 'backend-conventions',
    prompt: /\b(endpoints?|api|handlers?|cli|subcommands?|auth|backend|server)\b|servidor|эндпоинт|сервер/iu,
    file: /(^|[/\\])(api|handlers?|routes?|routers?|controllers?|cli|cmd|server|auth)([/\\._-]|$)/i,
    text: /http\.(Handle|ResponseWriter)|@(app|router)\.(get|post|put|patch|delete)|APIRouter|argparse|cobra\.Command|clap::/,
  },
  {
    name: 'ui-ux',
    prompt: /\b(ui|ux|screens?|login|sign[- ]?in|dialogs?|navigation|sidebar|i18n)\b|pantalla|interfaz|экран|интерфейс/iu,
    file: /\.([jt]sx|vue|svelte|html)$|(^|[/\\])(screens?|pages|views|components|ui|i18n|locales?)[/\\]/i,
    text: /@Composable|: View \{/,
  },
];

function wanted(input) {
  const tool = input.tool_input || {};
  const filePath = tool.file_path || '';
  const written = tool.content || tool.new_string || '';
  let touched = [];

  if (input.hook_event_name === 'UserPromptSubmit') {
    touched = CONVENTIONS.filter((skill) => skill.prompt.test(input.prompt || ''));
  } else if (input.hook_event_name === 'PreToolUse' && SOURCE.test(path.basename(filePath))) {
    touched = CONVENTIONS.filter((skill) => skill.file.test(filePath) || (skill.text && skill.text.test(written)));
  }
  return touched.map((skill) => skill.name);
}

inject(
  'code',
  wanted,
  (skill, dir) =>
    `CODE TASK. Rules of skills/${skill}, apply them from the first draft. Its references/ are in ${dir}: read the one that matches before writing.\n\n`,
);
