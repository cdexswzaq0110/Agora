'use strict';
// When a subscription CLI's login has expired, open its own login in a new window, so the engineer
// only has to finish signing in. Agora never sees or types credentials.
const { spawn } = require('node:child_process');

const COMMANDS = { claude: 'claude auth login', codex: 'codex login' };

function needsLogin(text) {
  const t = String(text || '');
  if (/Claude CLI 未登入|claude auth login|OAuth session expired/i.test(t)) return 'claude';
  if (/Codex 未登入|codex login/i.test(t)) return 'codex';
  return null;
}

function openLogin(cli) {
  if (!COMMANDS[cli] || process.env.AGORA_NO_LOGIN_WINDOW) return false;
  try {
    const child = process.platform === 'win32'
      ? spawn('cmd.exe', ['/d', '/s', '/c', `start "Agora ${cli} login" cmd /k ${COMMANDS[cli]}`],
          { windowsVerbatimArguments: true, detached: true, stdio: 'ignore' })
      : spawn(COMMANDS[cli].split(' ')[0], COMMANDS[cli].split(' ').slice(1), { detached: true, stdio: 'inherit' });
    child.on('error', () => {});
    child.unref();
    return true;
  } catch {
    return false;
  }
}

// Turn an expired-login error into an opened login window plus a short instruction.
function loginOnError(error) {
  const cli = needsLogin(error?.message);
  if (cli && openLogin(cli)) error.message += `\n已自動開啟 ${cli} 登入視窗，請在瀏覽器完成登入後重試同一步。`;
  return error;
}

// A subscription that ran out stops the stage. OmniRoute can route to providers the engineer connects
// in its own dashboard; Agora never enters keys or reroutes a role silently.
function quotaHint(error) {
  if (/usage limit|rate limit|已達使用上限|額度/i.test(error?.message || ''))
    error.message += '\n額度用完：可等額度恢復，或執行 uv run --locked scripts/tools.py router 開啟 OmniRoute，在它的儀表板連接你自己的供應商帳號後改用。';
  return error;
}

module.exports = { COMMANDS, needsLogin, openLogin, loginOnError, quotaHint };
