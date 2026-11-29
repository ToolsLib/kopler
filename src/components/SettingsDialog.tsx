import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { Search, X } from 'lucide-react';
import { Dialog } from './Dialog';

export type SettingsSection = 'general' | 'updates' | 'data';
const sections: { id: SettingsSection; label: string }[] = [
  { id: 'general', label: 'General' }, { id: 'updates', label: 'Updates' }, { id: 'data', label: 'Data' },
];
type Group = { id: string; section: SettingsSection; title: string; keywords: string; content: ReactNode };

export function SettingsDialog({ section, onSection, groups, busy, onClose, footer, notice, error, onUpdatesVisible }: {
  section: SettingsSection; onSection: (section: SettingsSection) => void; groups: Group[]; busy: boolean;
  onClose: () => void; footer: ReactNode; notice?: ReactNode; error?: ReactNode; onUpdatesVisible: () => void;
}) {
  const [query, setQuery] = useState('');
  const input = useRef<HTMLInputElement>(null);
  const body = useRef<HTMLDivElement>(null);
  const tabs = useRef(new Map<SettingsSection, HTMLButtonElement>());
  const terms = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const searching = terms.length > 0;
  const visible = groups.filter(group => searching
    ? terms.every(term => `${group.title} ${group.section} ${group.keywords}`.toLowerCase().includes(term))
    : group.section === section);
  useEffect(() => { if (body.current) body.current.scrollTop = 0; }, [section, query]);
  const updatesVisible = visible.some(group => group.id === 'updates');
  useEffect(() => { if (updatesVisible) onUpdatesVisible(); }, [updatesVisible, onUpdatesVisible]);

  function navigate(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    if (busy || event.altKey || event.ctrlKey || event.metaKey) return;
    const next = event.key === 'ArrowRight' ? (index + 1) % sections.length
      : event.key === 'ArrowLeft' ? (index + sections.length - 1) % sections.length
      : event.key === 'Home' ? 0 : event.key === 'End' ? sections.length - 1 : -1;
    if (next < 0) return;
    event.preventDefault();
    onSection(sections[next].id); tabs.current.get(sections[next].id)?.focus();
  }

  return <Dialog title="Settings" description="Appearance, shortcuts, updates, and local data." onClose={onClose} busy={busy} className="settings-dialog" initialFocus={input}
    onEscapeKeyDown={event => { if (query) { event.preventDefault(); if (!busy) { setQuery(''); input.current?.focus(); } } }}>
    <div className="search-box settings-search"><Search size={15} aria-hidden="true" />
      <input ref={input} type="search" aria-label="Search settings" placeholder="Search settings…" value={query} disabled={busy}
        onChange={event => setQuery(event.target.value)} />
      {query && <button className="icon-button" aria-label="Clear settings search" title="Clear search" disabled={busy} onClick={() => { setQuery(''); input.current?.focus(); }}><X size={13} /></button>}
    </div>
    {!searching && <div className="settings-tabs" role="tablist" aria-label="Settings sections">
      {sections.map((tab, index) => <button key={tab.id} id={`settings-tab-${tab.id}`} role="tab" aria-selected={section === tab.id}
        aria-controls="settings-panel" tabIndex={section === tab.id ? 0 : -1} disabled={busy}
        ref={button => { if (button) tabs.current.set(tab.id, button); else tabs.current.delete(tab.id); }}
        onKeyDown={event => navigate(event, index)} onClick={() => onSection(tab.id)}>{tab.label}</button>)}
    </div>}
    <div ref={body} className="settings-body" id="settings-panel" role={searching ? 'region' : 'tabpanel'}
      aria-label={searching ? 'Settings search results' : undefined} aria-labelledby={searching ? undefined : `settings-tab-${section}`}>
      {visible.map(group => <div className="settings-group" key={group.id}>{group.content}</div>)}
      {!visible.length && <p className="settings-empty" role="status">No settings found. Try “theme”, “updates”, or “export”.</p>}
    </div>
    <div className="settings-footer">{error}{notice}{footer}</div>
  </Dialog>;
}
