import { expect, test } from '@playwright/test';
import { desktopMock } from './desktop-mock';

test.beforeEach(async ({page}) => {
  await desktopMock(page); await page.goto('/');
  await expect(page.getByLabel('Capture text')).toBeVisible();
});

test('settings sections support keyboard navigation with a visible footer at minimum size', async ({page}) => {
  await page.setViewportSize({width:360,height:420});
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await expect(page.getByRole('searchbox', {name:'Search settings'})).toBeFocused();
  const general = page.getByRole('tab', {name:'General',exact:true});
  await expect(general).toHaveAttribute('aria-selected','true');
  await expect(page.getByRole('button', {name:'Light',exact:true})).toBeVisible();
  await expect(page.getByRole('button', {name:'Export JSON',exact:true})).toHaveCount(0);
  await general.focus(); await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('tab', {name:'Updates',exact:true})).toBeFocused();
  await expect(page.getByRole('button', {name:'Check for updates',exact:true})).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('tab', {name:'Data',exact:true})).toHaveAttribute('aria-selected','true');
  await expect(page.getByRole('button', {name:'Export JSON',exact:true})).toBeVisible();
  await expect(page.getByRole('button', {name:'Quit Kopler',exact:true})).toBeInViewport();
  await page.keyboard.press('Home'); await expect(general).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect(page.getByRole('tab', {name:'Data',exact:true})).toBeFocused();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test('search finds settings across sections, keeps controls usable, and clears without closing', async ({page}) => {
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Data',exact:true}).click();
  const search = page.getByRole('searchbox', {name:'Search settings'});
  await search.fill('dark theme');
  await expect(page.getByRole('region', {name:'Settings search results'})).toBeVisible();
  await expect(page.getByRole('button', {name:'Export JSON',exact:true})).toHaveCount(0);
  await page.getByRole('button', {name:'Dark',exact:true}).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme','dark');
  await search.fill('BACKUP');
  await page.getByRole('button', {name:'Export JSON',exact:true}).click();
  await expect(page.getByRole('dialog').getByRole('status').filter({hasText:'Exported 0 items'})).toBeVisible();
  await search.fill('automatic updates');
  await expect(page.getByRole('checkbox', {name:'Check for updates automatically'})).toBeVisible();
  await search.fill('folder');
  await expect(page.getByRole('button', {name:'Open data folder',exact:true})).toBeVisible();
  await search.fill('nothing matches this');
  await expect(page.getByRole('status').filter({hasText:'No settings found'})).toBeVisible();
  await expect(page.getByRole('button', {name:'Quit Kopler',exact:true})).toBeVisible();
  await search.press('Escape');
  await expect(search).toHaveValue('');
  await expect(page.getByRole('tab', {name:'Data',exact:true})).toHaveAttribute('aria-selected','true');
  await expect(page.getByRole('dialog', {name:'Settings',exact:true})).toBeVisible();
  await search.fill('keyboard');
  await expect(page.getByLabel('Global shortcut', {exact:true})).toBeVisible();
  await page.getByRole('button', {name:'Clear settings search'}).click();
  await expect(search).toBeFocused();
  await search.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await page.evaluate(() => (window as any).testNative.finished)).toBe('');
});

test('updates viewed through search do not prompt again and reminders open the Updates section', async ({page}) => {
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('searchbox', {name:'Search settings'}).fill('updates');
  await page.evaluate(() => { (window as any).testNative.availableUpdate = {version:'0.1.8',notes:'Next release'}; });
  await page.getByRole('button', {name:'Check for updates',exact:true}).click();
  await expect(page.getByLabel('Update status')).toContainText('0.1.8');
  await page.getByRole('button', {name:'Close dialog',exact:true}).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await page.getByRole('button', {name:'Update available',exact:true}).click();
  await expect(page.getByRole('tab', {name:'Updates',exact:true})).toHaveAttribute('aria-selected','true');
  await expect(page.getByRole('searchbox', {name:'Search settings'})).toHaveValue('');
  await expect(page.getByRole('button', {name:'Install and restart',exact:true})).toBeVisible();
});
