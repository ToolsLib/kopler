import { expect, test } from '@playwright/test';
import { desktopMock } from './desktop-mock';

test.beforeEach(async ({page}) => { await desktopMock(page); await page.goto('/'); await expect(page.getByLabel('Capture text')).toBeVisible(); });

test('prereleases are opt-in, persist on restart and clear when returning to stable', async ({page}) => {
  await page.evaluate(() => localStorage.setItem('test-prerelease', '0.2.0-beta.10'));
  await page.reload();
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('searchbox').fill('unstable');
  const option = page.getByRole('checkbox', {name:'Include prereleases'});
  const status = page.getByLabel('Update status');
  await expect(option).not.toBeChecked();
  await expect(status).toContainText('latest version');
  await option.check();
  await expect(status).toContainText('0.2.0-beta.10');
  await expect(status).toContainText('may be unstable');
  await page.getByRole('button', {name:'Release notes'}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.openedUrl)).toBe('https://github.com/ToolsLib/kopler/releases/tag/v0.2.0-beta.10');
  await page.reload();
  const prompt = page.getByRole('dialog', {name:'Update available'});
  await expect(prompt).toContainText('prerelease may be unstable');
  await prompt.getByRole('button', {name:'Not now'}).click();
  await page.getByRole('button', {name:'Update available'}).click();
  await expect(option).toBeChecked();
  await option.uncheck();
  await expect(status).toContainText('latest version');
  await expect(page.getByRole('button', {name:'Install and restart'})).toHaveCount(0);
  expect(await page.evaluate(() => (window as any).testNative.installRequests ?? 0)).toBe(0);
});

test('manual prerelease checks respect automatic opt-out and failed preference saves', async ({page}) => {
  await page.evaluate(() => localStorage.setItem('test-prerelease', '0.2.0-rc.1'));
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Updates'}).click();
  await page.getByRole('checkbox', {name:'Check for updates automatically'}).uncheck();
  const option = page.getByRole('checkbox', {name:'Include prereleases'});
  await page.evaluate(() => { (window as any).testNative.failSave = true; });
  await option.click();
  await expect(page.getByRole('alert')).toContainText('Storage is full');
  await expect(option).not.toBeChecked();
  await page.evaluate(() => { (window as any).testNative.failSave = false; });
  await option.check();
  await expect(option).toBeChecked();
  expect(await page.evaluate(() => (window as any).testNative.updateChecks)).toBe(1);
  await page.getByRole('button', {name:'Check for updates',exact:true}).click();
  await expect(page.getByLabel('Update status')).toContainText('0.2.0-rc.1');
  await page.getByRole('button', {name:'Install and restart'}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.installRequests)).toBe(1);
});

test('manual checks report the actual app version, up-to-date state, and retry after a network failure', async ({page}) => {
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Updates',exact:true}).click();
  await expect(page.getByText('Kopler 0.1.2', {exact:true}).last()).toBeVisible();
  await page.evaluate(() => { (window as any).testNative.failUpdateCheck = true; });
  await page.getByRole('button', {name:'Check for updates',exact:true}).click();
  await expect(page.getByRole('alert')).toContainText('Could not check for updates');
  await page.evaluate(() => { (window as any).testNative.failUpdateCheck = false; });
  await page.getByRole('button', {name:'Check for updates',exact:true}).click();
  await expect(page.locator('.updates-setting')).toContainText('latest version');
  await expect(page.getByRole('alert')).toHaveCount(0);
});

test('startup offers Update now or Not now, respects dismissal, and the opt-out persists', async ({page}) => {
  await page.setViewportSize({width:360,height:420});
  await page.evaluate(() => { localStorage.setItem('test-available-update', JSON.stringify({version:'0.1.3',notes:'Next release'})); });
  await page.clock.install();
  await page.reload(); await expect(page.getByLabel('Capture text')).toBeVisible();
  // The startup request must run without advancing the clock past a delay.
  await expect.poll(() => page.evaluate(() => (window as any).testNative.updateChecks ?? 0)).toBe(1);
  await expect(page.getByRole('dialog', {name:'Update available',exact:true})).toContainText('Kopler 0.1.3');
  await expect(page.getByRole('button', {name:'Not now',exact:true})).toBeFocused();
  await expect(page.getByRole('button', {name:'Update now',exact:true})).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.getByRole('button', {name:'Not now',exact:true}).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await page.getByLabel('Capture text').fill('Keep working');
  await expect(page.getByRole('button', {name:'Update available',exact:true})).toBeVisible();
  await expect(page.getByLabel('Capture text')).toBeFocused();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.installRequests ?? 0)).toBe(0);
  await page.clock.fastForward(6 * 60 * 60 * 1000);
  await expect.poll(() => page.evaluate(() => (window as any).testNative.updateChecks ?? 0)).toBe(2);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByLabel('Capture text')).toHaveValue('Keep working');
  await page.getByRole('button', {name:'Update available',exact:true}).click();
  expect(await page.evaluate(() => (window as any).testNative.updateChecks)).toBe(2);
  await page.getByRole('checkbox', {name:'Check for updates automatically'}).uncheck();
  await expect(page.getByRole('checkbox', {name:'Check for updates automatically'})).not.toBeChecked();
  await page.reload(); await expect(page.getByLabel('Capture text')).toBeVisible();
  await page.clock.fastForward(7 * 60 * 60 * 1000);
  expect(await page.evaluate(() => (window as any).testNative.updateChecks ?? 0)).toBe(0);
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Updates',exact:true}).click();
  await expect(page.getByRole('checkbox', {name:'Check for updates automatically'})).not.toBeChecked();
});

test('install waits for pending writes and a failed save prevents the installer from running', async ({page}) => {
  await page.evaluate(() => { localStorage.setItem('test-available-update', JSON.stringify({version:'0.1.3',notes:'Next release'})); });
  await page.reload();
  await expect(page.getByRole('dialog', {name:'Update available',exact:true})).toBeVisible();
  // Simulate a last pending input event before accepting the prompt.
  await page.getByLabel('Capture text').evaluate(element => {
    (window as any).testNative.failSave = true;
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value')!.set!.call(element,'A draft that must survive');
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
  await page.getByRole('button', {name:'Update now',exact:true}).click();
  await expect(page.getByRole('alert')).toContainText('Storage is full');
  expect(await page.evaluate(() => (window as any).testNative.installRequests ?? 0)).toBe(0);
  await page.evaluate(() => { (window as any).testNative.failSave = false; });
  await page.getByRole('button', {name:'Install and restart',exact:true}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.finished)).toBe('update');
  expect(await page.evaluate(() => (window as any).testNative.draftAtInstall.body)).toBe('A draft that must survive');
});

test('signature or download failure retains the draft and permits retry', async ({page}) => {
  await page.getByLabel('Capture text').fill('Keep my unfinished prompt');
  await page.evaluate(() => { Object.assign((window as any).testNative,{availableUpdate:{version:'0.1.3',notes:'Next release'},failUpdateInstall:true}); });
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Updates',exact:true}).click();
  await page.getByRole('button', {name:'Check for updates',exact:true}).click();
  await page.getByRole('button', {name:'Install and restart',exact:true}).click();
  await expect(page.getByRole('alert')).toContainText('signature verification failed');
  await expect(page.getByLabel('Capture text')).toHaveValue('Keep my unfinished prompt');
  await expect(page.getByRole('button', {name:'Install and restart',exact:true})).toBeEnabled();
  await page.evaluate(() => { (window as any).testNative.failUpdateInstall = false; });
  await page.getByRole('button', {name:'Install and restart',exact:true}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.finished)).toBe('update');
});

test('package-managed builds offer the release download instead of self-installation', async ({page}) => {
  await page.evaluate(() => {
    localStorage.setItem('test-no-self-install','true');
    localStorage.setItem('test-available-update',JSON.stringify({version:'0.1.3',notes:'Next release'}));
  });
  await page.reload(); await expect(page.getByLabel('Capture text')).toBeVisible();
  const prompt = page.getByRole('dialog', {name:'Update available',exact:true});
  await expect(prompt).toBeVisible();
  await expect(prompt.getByRole('button', {name:'Update now',exact:true})).toHaveCount(0);
  await prompt.getByRole('button', {name:'Download update',exact:true}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.openedUrl)).toBe('https://github.com/ToolsLib/kopler/releases/tag/v0.1.3');
  expect(await page.evaluate(() => (window as any).testNative.installRequests ?? 0)).toBe(0);
});

test('a new version prompts again after other dialogs close, and Escape postpones it', async ({page}) => {
  await page.evaluate(() => { localStorage.setItem('test-available-update', JSON.stringify({version:'0.1.3',notes:'Next release'})); });
  await page.clock.install();
  await page.reload();
  await page.getByRole('button', {name:'Not now',exact:true}).click();
  await page.getByRole('button', {name:'New project',exact:true}).click();
  await page.evaluate(() => { (window as any).testNative.availableUpdate = {version:'0.1.4',notes:'Another release'}; });
  await page.clock.fastForward(6 * 60 * 60 * 1000);
  await expect(page.getByRole('dialog', {name:'Update available',exact:true})).toHaveCount(0);
  await expect(page.getByLabel('Project name')).toBeVisible();
  await page.getByRole('button', {name:'Close dialog',exact:true}).click();
  await expect(page.getByRole('dialog', {name:'Update available',exact:true})).toContainText('Kopler 0.1.4');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await page.clock.fastForward(6 * 60 * 60 * 1000);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await page.evaluate(() => (window as any).testNative.installRequests ?? 0)).toBe(0);
  expect(await page.evaluate(() => (window as any).testNative.finished)).toBe('');
});
