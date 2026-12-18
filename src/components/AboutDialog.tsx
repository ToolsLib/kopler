import { Dialog } from './Dialog';
import sqlcipher from '../SQLCipher-LICENSE.txt?raw';
import openssl from '../OpenSSL-LICENSE.txt?raw';

export function AboutDialog({ version, onClose }: { version: string; onClose: () => void }) {
  return <Dialog title="About Kopler" description={`Version ${version}`} onClose={onClose} className="about-dialog">
    <h3>Encryption licenses</h3>
    <details name="license">
      <summary>SQLCipher</summary>
      <pre tabIndex={0}>{sqlcipher}</pre>
    </details>
    <details name="license">
      <summary>OpenSSL</summary>
      <pre tabIndex={0}>{openssl}</pre>
    </details>
  </Dialog>;
}
