import { expect, test, type Page } from '@playwright/test';
import { desktopMock } from './desktop-mock';

const password = '1234';
const button = (page: Page, name: string) => page.getByRole('button', {name, exact:true});

async function enable(page: Page) {
  await desktopMock(page);
  await page.goto('/');
  await page.getByLabel('Capture text').fill('Private draft');
  await button(page, 'Settings').click();
  await page.getByRole('searchbox').fill('password');
  await button(page, 'Enable encryption').click();
  await page.getByLabel('New password').fill(password);
  await page.getByLabel('Confirm password').fill('mismatched');
  await button(page, 'Enable encryption').click();
  await expect(page.getByRole('alert')).toContainText('don’t match');
  await page.getByLabel('Confirm password').fill(password);
  await button(page, 'Enable encryption').click();
  await expect(button(page, 'Done')).toBeDisabled();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('textbox', {name:'Recovery code'})).toHaveValue('K1-mock-recovery-code');
  await page.getByLabel('I saved my recovery code').check();
  await button(page, 'Done').click();
}

test('four characters are accepted for password changes and three are rejected', async ({page}) => {
  await enable(page);
  await button(page, 'Change password').click();
  await page.getByLabel('Current password').fill(password);
  await page.getByLabel('New password').fill('ab🔑');
  await page.getByLabel('Confirm password').fill('ab🔑');
  await button(page, 'Change password').click();
  await expect(page.getByRole('alert')).toContainText('at least 4 characters');
  await page.getByLabel('New password').fill('abc🔑');
  await page.getByLabel('Confirm password').fill('abc🔑');
  await button(page, 'Change password').click();
  await expect(page.getByRole('dialog').getByRole('status')).toContainText('Password changed');
});

test('the main window About dialog contains both licenses outside Settings', async ({page}) => {
  await page.setViewportSize({width:360,height:420});
  await desktopMock(page);
  await page.goto('/');
  await button(page, 'About Kopler').click();
  const about = page.getByRole('dialog', {name:'About Kopler'});
  await expect(about).toContainText('Version 0.1.2');
  for (const [name, text] of [['SQLCipher', 'ZETETIC LLC'], ['OpenSSL', 'Apache License']]) {
    await about.getByText(name, {exact:true}).click();
    const license = about.locator('pre').filter({hasText:text});
    await expect(license).toBeVisible();
    expect(await license.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight > el.clientHeight)).toBe(true);
    await expect(button(page, 'Close dialog')).toBeInViewport();
  }
  await page.keyboard.press('Escape');
  await expect(about).toHaveCount(0);
  await button(page, 'Settings').click();
  await page.getByRole('tab', {name:'Data'}).click();
  await expect(button(page, 'Enable encryption')).toBeVisible();
  await expect(page.getByText('Encryption licenses')).toHaveCount(0);
});

test('protect data, confirm plaintext export and lock without exposing the draft', async ({page}) => {
  await enable(page);
  await button(page, 'Export JSON').click();
  await expect(button(page, 'Cancel')).toBeFocused();
  await button(page, 'Cancel').click();
  await button(page, 'Export JSON').click();
  await button(page, 'Export unencrypted JSON').click();
  await expect(page.getByRole('dialog').getByRole('status')).toContainText('Exported');
  await button(page, 'Lock now').click();
  await expect(page.getByRole('heading', {name:'Unlock Kopler'})).toBeVisible();
  await expect(page.getByLabel('Capture text')).toHaveCount(0);
  await expect(page.getByLabel('Remember on this device')).not.toBeChecked();
  const field = page.getByLabel('Password', {exact:true});
  await field.fill('wrong');
  await button(page, 'Unlock').click();
  await expect(page.getByRole('alert')).toContainText('Incorrect');
  await field.fill(password);
  await page.getByLabel('Remember on this device').check();
  await button(page, 'Unlock').click();
  await expect(page.getByLabel('Capture text')).toHaveValue('Private draft');
  expect(await page.evaluate(() => (window as any).testNative.remember)).toBe(true);
  await button(page, 'Lock Kopler').click();
  await expect(page.getByRole('heading', {name:'Unlock Kopler'})).toBeVisible();
});

test('a failed autosave during session lock stays private and can be retried after unlock', async ({page}) => {
  await enable(page);
  await button(page, 'Close dialog').click();
  await page.evaluate(() => { (window as any).testNative.failSave = true; });
  await page.getByLabel('Capture text').fill('Still here');
  await page.evaluate(() => (window as any).testNative.emit('session-lock'));
  await expect(button(page, 'Unlock')).toBeVisible();
  await expect(page.getByLabel('Capture text')).toHaveCount(0);
  await button(page, 'Quit Kopler').click();
  await expect(page.getByRole('alert')).toContainText('before quitting');
  await page.evaluate(() => { (window as any).testNative.failSave = false; });
  await page.getByLabel('Password', {exact:true}).fill(password);
  await button(page, 'Unlock').click();
  await expect(page.getByLabel('Capture text')).toHaveValue('Still here');
  await expect.poll(() => page.evaluate(() => JSON.parse(localStorage.getItem('test-native-state')!).draft.body)).toBe('Still here');
});

test('session lock flushes the latest draft and recovery requires a new password', async ({page}) => {
  await page.setViewportSize({width:360,height:420});
  await enable(page);
  await button(page, 'Close dialog').click();
  await page.getByLabel('Capture text').fill('Last keystrokes');
  await page.evaluate(() => (window as any).testNative.emit('session-lock'));
  await button(page, 'Use recovery code').click();
  await page.getByLabel('Recovery code').fill('K1-mock-recovery-code');
  await page.getByLabel('New password').fill(password);
  await page.getByLabel('Confirm password').fill(password);
  await button(page, 'Reset and unlock').click();
  await expect(page.getByLabel('Capture text')).toHaveValue('Last keystrokes');
});
