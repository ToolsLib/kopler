import { expect, test } from '@playwright/test';
import { desktopMock } from './desktop-mock';

test.beforeEach(async ({page}) => {
  await desktopMock(page); await page.goto('/');
  await expect(page.getByLabel('Capture text')).toBeVisible();
});

test('choosing a folder requires confirmation and both cancel paths keep the current location', async ({page}) => {
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('searchbox', {name:'Search settings'}).fill('location');
  await page.getByRole('button', {name:'Choose folder…',exact:true}).click();
  await expect(page.getByRole('dialog', {name:'Settings',exact:true})).toBeVisible();
  expect(await page.evaluate(() => (window as any).testNative.dataMoves ?? 0)).toBe(0);
  await page.evaluate(() => { (window as any).testNative.nextDataDirectory = 'D:/Kopler notes'; });
  await page.getByRole('button', {name:'Choose folder…',exact:true}).click();
  const confirmation = page.getByRole('dialog', {name:'Move your data?',exact:true});
  await expect(confirmation).toContainText('D:/Kopler notes');
  await expect(confirmation).toContainText('isolated-test-data');
  await expect(page.getByRole('button', {name:'Cancel',exact:true})).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('tab', {name:'Data',exact:true})).toHaveAttribute('aria-selected','true');
  expect(await page.evaluate(() => (window as any).testNative.dataMoves ?? 0)).toBe(0);
  expect(await page.evaluate(() => (window as any).testNative.finished)).toBe('');
});

test('moving waits for pending writes, preserves data on failure, and retains images after restart', async ({page}) => {
  await page.evaluate(async () => {
    const native = (window as any).__TAURI_INTERNALS__;
    const canvas = document.createElement('canvas'); canvas.width = 20; canvas.height = 20;
    const images = await native.invoke('import_images', {dataUrls:[canvas.toDataURL()]});
    await native.invoke('create_item', {input:{body:'Keep this note',kind:'note',projectId:null,images}});
  });
  await page.reload(); await expect(page.locator('.item img')).toHaveCount(1);
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Data',exact:true}).click();
  await page.evaluate(() => { (window as any).testNative.nextDataDirectory = 'D:/Kopler notes'; });
  await page.getByRole('button', {name:'Choose folder…',exact:true}).click();
  await page.getByLabel('Capture text').evaluate(element => {
    (window as any).testNative.failSave = true;
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value')!.set!.call(element,'A draft saved before moving');
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
  await page.getByRole('button', {name:'Move and restart',exact:true}).click();
  await expect(page.getByRole('alert')).toContainText('Storage is full');
  expect(await page.evaluate(() => (window as any).testNative.dataMoves ?? 0)).toBe(0);
  await page.evaluate(() => { Object.assign((window as any).testNative,{failSave:false,failDataMove:true}); });
  await page.getByRole('button', {name:'Move and restart',exact:true}).click();
  await expect(page.getByRole('alert')).toContainText('already contains Kopler data');
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('test-native-state')!).dataPath)).toBeUndefined();
  await page.evaluate(() => { (window as any).testNative.failDataMove = false; });
  await page.getByRole('button', {name:'Move and restart',exact:true}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.finished)).toBe('move-data');
  expect(await page.evaluate(() => (window as any).testNative.draftAtMove.body)).toBe('A draft saved before moving');
  expect(await page.evaluate(() => (window as any).testNative.itemsAtMove[0].images.length)).toBe(1);
  await page.reload();
  await expect(page.getByLabel('Capture text')).toHaveValue('A draft saved before moving');
  await expect(page.locator('.item img')).toHaveCount(1);
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Data',exact:true}).click();
  await expect(page.locator('.data-path')).toHaveText('D:/Kopler notes');
});

test('an environment-controlled data location cannot be changed in settings', async ({page}) => {
  await page.evaluate(() => localStorage.setItem('test-data-location-override','true'));
  await page.reload();
  await page.getByRole('button', {name:'Settings',exact:true}).click();
  await page.getByRole('tab', {name:'Data',exact:true}).click();
  await expect(page.getByRole('button', {name:'Choose folder…',exact:true})).toBeDisabled();
  await expect(page.getByText('The data location is controlled by KOPLER_DATA_DIR for this session.')).toBeVisible();
});

test('recovery retries restart the app to reopen an unavailable custom folder', async ({page}) => {
  await page.evaluate(() => localStorage.setItem('test-bootstrap-error','Your data folder is unavailable. Reconnect it, then reload Kopler.'));
  await page.reload();
  await expect(page.getByRole('alert')).toContainText('data folder is unavailable');
  await page.getByRole('button', {name:'Try again',exact:true}).click();
  await expect.poll(() => page.evaluate(() => (window as any).testNative.finished)).toBe('restart');
});
