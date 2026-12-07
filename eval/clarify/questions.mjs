// The questions of a delivery document as the approval gate shows them: the page's own parser
// (web/js/session.js `gateQuestions`), cut out of the module so it runs without a browser.
import { readFileSync } from 'node:fs';

const src = readFileSync(new URL('../../web/js/session.js', import.meta.url), 'utf8');
const fn = src.match(/^function gateQuestions\(r\) \{[\s\S]*?^\}/m)[0];
const gateQuestions = new Function(`${fn}; return gateQuestions;`)();
console.log(JSON.stringify(gateQuestions({ plan: { text: readFileSync(process.argv[2], 'utf8') } })));
