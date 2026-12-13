import { useRef, useState, type FormEvent, type ReactNode } from 'react';
import { LockKeyhole, ShieldCheck } from 'lucide-react';
import { api } from '../api';
import { Dialog } from './Dialog';
import license from '../SQLCipher-LICENSE.txt?raw';
import openssl from '../OpenSSL-LICENSE.txt?raw';

export type ProtectionMode = 'enable' | 'change' | 'renew';
const titles = {enable: 'Enable encryption', change: 'Change password', renew: 'Replace recovery code'};

function NewPassword({disabled}: {disabled: boolean}) {
  return <>
    <label>New password<input required type="password" name="password" autoComplete="new-password" disabled={disabled} /></label>
    <label>Confirm password<input required type="password" name="confirm" autoComplete="new-password" disabled={disabled} /></label>
    <p className="field-help">Use at least 12 characters. A few unrelated words work well.</p>
  </>;
}

function validate(data: FormData) {
  const password = String(data.get('password'));
  if ([...password.trim()].length < 12) return 'Use at least 12 characters for your password.';
  return password === data.get('confirm') ? '' : 'The passwords don’t match.';
}

export function Unlock({busy, run, error, clearError, onUnlocked, onQuit}: {
  busy: boolean; run: (fn: () => Promise<void>) => void; error: ReactNode; clearError: () => void; onUnlocked: () => void; onQuit: () => void;
}) {
  const [reset, setReset] = useState(false);
  const [validation, setValidation] = useState('');
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const issue = reset ? validate(data) : '';
    setValidation(issue);
    if (!issue) run(async () => {
      await api.unlock(String(data.get('password')), reset ? String(data.get('recovery')) : null, data.has('remember'));
      onUnlocked();
    });
  }
  return <section className="unlock-pane"><form key={String(reset)} className="vault-form" onSubmit={submit}>
    <LockKeyhole size={21} aria-hidden="true" />
    <h1>{reset ? 'Reset your password' : 'Unlock Kopler'}</h1>
    {reset ? <>
      <label>Recovery code<input name="recovery" autoComplete="off" autoFocus required spellCheck={false} disabled={busy} /></label>
      <NewPassword disabled={busy} />
    </> : <>
      <label>Password<input type="password" name="password" autoComplete="current-password" autoFocus required disabled={busy} /></label>
      <label className="vault-check"><input type="checkbox" name="remember" disabled={busy} /> Remember on this device</label>
      <p className="field-help">Remembering lets anyone using this desktop account open Kopler. Locking Kopler clears this choice.</p>
    </>}
    {validation ? <p role="alert" className="dialog-error">{validation}</p> : error}
    <button className="primary" disabled={busy}>{busy ? 'Unlocking…' : reset ? 'Reset and unlock' : 'Unlock'}</button>
    <button type="button" className="text-button" disabled={busy} onClick={() => {setReset(!reset); setValidation(''); clearError();}}>
      {reset ? 'Use password' : 'Use recovery code'}
    </button>
    <button type="button" className="text-button" disabled={busy} onClick={onQuit}>Quit Kopler</button>
  </form></section>;
}

export function ProtectionDialog({mode, busy, onClose, error, submit}: {
  mode: ProtectionMode; busy: boolean; onClose: () => void; error: ReactNode;
  submit: (password: string, current: string | null, renew: boolean) => void;
}) {
  const [validation, setValidation] = useState('');
  function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const issue = mode === 'renew' ? '' : validate(data);
    setValidation(issue);
    if (!issue) submit(String(data.get('password')), mode === 'change' ? String(data.get('current')) : null, mode === 'renew');
  }
  return <Dialog title={titles[mode]} busy={busy} onClose={onClose} description={mode === 'enable'
    ? 'Kopler needs space for a second copy. It verifies the encrypted copy before replacing your database. Older backups, exports and previous folders stay as they are.'
    : mode === 'renew' ? 'Your previous code will stop working for this database. Store the new code separately.'
    : 'Your recovery code stays valid. Previous backups still use their original password.'}>
    <form className="vault-form" onSubmit={save}>
      {mode !== 'enable' && <label>Current password<input name={mode === 'renew' ? 'password' : 'current'} type="password" autoComplete="current-password" disabled={busy} required /></label>}
      {mode !== 'renew' && <NewPassword disabled={busy} />}
      {mode === 'enable' && <p className="field-help">Save the recovery code shown next. If you lose both your password and code, Kopler can’t recover your data.</p>}
      {validation ? <p role="alert" className="dialog-error">{validation}</p> : error}
      <div className="dialog-footer"><button type="button" disabled={busy} onClick={onClose}>Cancel</button>
        <button className="primary" disabled={busy}>{busy ? mode === 'enable' ? 'Encrypting…' : 'Saving…' : titles[mode]}</button></div>
    </form>
  </Dialog>;
}

export function RecoveryCode({code, onClose}: {code: string; onClose: () => void}) {
  const [saved,setSaved] = useState(false);
  const input = useRef<HTMLTextAreaElement>(null);
  return <Dialog title="Save your recovery code" description="Keep this code somewhere safe, separate from your Kopler data. Anyone with the code and your data folder can unlock your notes." onClose={() => {if (saved) onClose();}} busy={!saved}>
    <div className="vault-form">
      <textarea rows={2} ref={input} aria-label="Recovery code" readOnly value={code} spellCheck={false} onFocus={event => event.target.select()} />
      <button onClick={() => {input.current?.focus(); input.current?.select();}}>Select code</button>
      <label className="vault-check"><input type="checkbox" checked={saved} onChange={event => setSaved(event.target.checked)} /> I saved my recovery code</label>
      <button className="primary" disabled={!saved} onClick={onClose}>Done</button>
    </div>
  </Dialog>;
}

export function EncryptionSettings({encrypted, busy, show, lock}: {
  encrypted: boolean; busy: boolean; show: (mode: ProtectionMode) => void; lock: () => void;
}) {
  return <div className="settings-section">
    <h3 className="vault-heading">{encrypted ? <ShieldCheck size={15} /> : <LockKeyhole size={14} />} Local encryption</h3>
    <p className="field-help">{encrypted
      ? 'On · Back up the entire data folder, including kopler.keys.json. Hiding keeps Kopler unlocked. Locking forgets this device.'
      : 'Protect your notes, tasks, images and drafts with a password. No account required.'}</p>
    <div className="button-row vault-actions">
      {encrypted && <button className="primary" disabled={busy} onClick={lock}>Lock now</button>}
      <button disabled={busy} onClick={() => show(encrypted ? 'change' : 'enable')}>{encrypted ? 'Change password' : 'Enable encryption'}</button>
      {encrypted && <button className="text-button" disabled={busy} onClick={() => show('renew')}>Replace recovery code</button>}
    </div>
    <details className="vault-license"><summary>Encryption licenses</summary><pre>SQLCipher{'\n'}{license}{'\n'}OpenSSL{'\n'}{openssl}</pre></details>
  </div>;
}
