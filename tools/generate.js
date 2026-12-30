#!/usr/bin/env node
'use strict';
// data/services.json 에서 src/services.rs 와 src/methods.rs 를 만든다. 사용: node tools/generate.js
const fs = require('fs');
const path = require('path');
const root = path.join(__dirname, '..');
const services = JSON.parse(fs.readFileSync(path.join(root, 'data', 'services.json'), 'utf8'));

const KEYWORDS = new Set(['as', 'break', 'const', 'continue', 'crate', 'else', 'enum', 'extern', 'false', 'fn', 'for', 'if', 'impl', 'in', 'let', 'loop', 'match', 'mod', 'move', 'mut', 'pub', 'ref', 'return', 'self', 'static', 'struct', 'super', 'trait', 'true', 'type', 'unsafe', 'use', 'where', 'while', 'async', 'await', 'dyn', 'abstract', 'become', 'box', 'do', 'final', 'macro', 'override', 'priv', 'typeof', 'unsized', 'virtual', 'yield', 'try']);
function snake(name) {
	const s = name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z]+)([A-Z][a-z])/g, '$1_$2').toLowerCase();
	return s;
}
const seen = new Set();
for (const s of services) {
	s.snake = snake(s.name);
	if (seen.has(s.snake)) throw new Error('이름 충돌: ' + s.snake);
	seen.add(s.snake);
	s.rname = KEYWORDS.has(s.snake) ? s.snake + '_' : s.snake;
	s.konst = s.snake.toUpperCase();
}
const q = (v) => JSON.stringify(v);
let rs = '// 자동 생성 파일입니다. tools/generate.js 로 다시 만드세요. 직접 고치지 마세요.\nuse crate::{BodyKind, Method, OutputKind, ServiceDef};\n\n';
for (const s of services) {
	rs += `pub static ${s.konst}: ServiceDef = ServiceDef { name: ${q(s.name)}, endpoint: ${q(s.endpoint)}, method: Method::${s.method === 'GET' ? 'Get' : 'Post'}, body: BodyKind::${s.json ? 'Json' : 'Form'}, output: OutputKind::${s.output === 'binary' ? 'Binary' : s.output === 'auto' ? 'Auto' : 'Json'}, timeout_ms: ${s.timeoutMs || 0}, filename: ${s.filename ? 'Some(' + q(s.filename) + ')' : 'None'} };\n`;
}
rs += `\npub static ALL: [&ServiceDef; ${services.length}] = [\n` + services.map((s) => `    &${s.konst},`).join('\n') + '\n];\n';
fs.writeFileSync(path.join(root, 'src', 'services.rs'), rs);

let m = '// 자동 생성 파일입니다. tools/generate.js 로 다시 만드세요. 직접 고치지 마세요.\nuse crate::services;\nuse crate::{Body, Client, Error, Response};\n\nimpl Client {\n';
for (const s of services) {
	m += `    pub fn ${s.rname}(&self, body: &Body) -> Result<Response, Error> {\n        self.call(&services::${s.konst}, body)\n    }\n`;
}
m += '}\n';
fs.writeFileSync(path.join(root, 'src', 'methods.rs'), m);
console.log('서비스 ' + services.length + '개 생성');
