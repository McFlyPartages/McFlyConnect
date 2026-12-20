import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const script = fileURLToPath(new URL('./ci-step.sh', import.meta.url));
const bash = spawnSync('bash', ['--version']);
const run = (...args) => spawnSync('bash', [script, ...args], { encoding: 'utf8' });

test('ci-step keeps a successful command untouched', { skip: bash.status !== 0 }, () => {
  const result = run('Fine step', 'bash', '-c', 'echo hello');
  assert.equal(result.status, 0);
  assert.equal(result.stdout, 'hello\n');
  assert.doesNotMatch(result.stdout, /::error/);
});

test('ci-step keeps the exit code and annotates the last 40 lines of a failure', { skip: bash.status !== 0 }, () => {
  const result = run('Fake: failing step', 'bash', '-c',
    'for i in $(seq 1 60); do echo "line $i 100%"; done; echo "token=abc123def"; echo ghp_SECRETVALUE999; exit 7');
  assert.equal(result.status, 7, 'the exit code is preserved');
  const annotation = result.stdout.split('\n').find(line => line.startsWith('::error'));
  assert.ok(annotation, 'an annotation is emitted');
  assert.match(annotation, /^::error title=Fake  failing step::exit code 7%0A/);
  assert.ok(!annotation.includes('\n') && annotation.includes('%0A'), 'newlines are escaped');
  assert.ok(annotation.includes('line 60 100%25'), 'the last lines are kept and % is escaped');
  assert.ok(!annotation.includes('line 20 '), 'older lines are cut (40 lines kept)');
  assert.ok(!annotation.includes('abc123def') && !annotation.includes('ghp_SECRETVALUE999'), 'secrets are redacted');
  assert.match(annotation, /\[redacted\]/);
});

test('ci-step reports a missing command as a failure', { skip: bash.status !== 0 }, () => {
  const result = run('Missing', 'definitely-not-a-command-xyz');
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /::error title=Missing::/);
});
