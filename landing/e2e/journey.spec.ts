import { expect, test } from '@playwright/test';
import { t } from '../src/i18n';

const DOWNLOAD = 'https://github.com/sooua/defender-control/releases/latest';

test('every language exposes the same copy keys', () => {
  const en = Object.keys(t.en).sort();
  for (const lang of ['zh', 'ja', 'ko'] as const) {
    expect(Object.keys(t[lang]).sort()).toEqual(en);
    for (const key of en) {
      expect(t[lang][key].trim().length).toBeGreaterThan(0);
    }
  }
});

test('download sits after the security warning and opens the latest release', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/');

  await expect(page.getByRole('heading', { level: 1 })).toContainText(/Defender\s+in one/);
  const risk = page.getByText("Disabling Defender lowers this PC's security");
  const heroDownload = page.getByRole('link', { name: 'Download for Windows' }).first();
  await expect(risk).toBeVisible();
  await expect(heroDownload).toBeVisible();

  const riskBox = await risk.boundingBox();
  const downloadBox = await heroDownload.boundingBox();
  expect(riskBox).not.toBeNull();
  expect(downloadBox).not.toBeNull();
  expect(riskBox!.y + riskBox!.height).toBeLessThanOrEqual(downloadBox!.y);

  for (const link of await page.getByRole('link', { name: /^Download/ }).all()) {
    await expect(link).toHaveAttribute('href', DOWNLOAD);
  }
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute(
    'href',
    'https://defender-control.errooe.com/',
  );
  await expect(page.getByRole('heading', { name: 'Four languages, detected automatically' })).toHaveCount(0);
  await expect(page.getByText('Follows the system language, and remembers your choice.')).toBeVisible();
  await expect(
    page.getByText('Chosen in the disable confirmation and remembered.'),
  ).toBeVisible();
  await expect(page.locator('#how')).toContainText('known defaults when none exists');
  await expect(page.locator('#how')).not.toContainText('restores every default');
});

test('language choice survives a reload and is reachable from the keyboard', async ({ page }) => {
  await page.goto('/');
  const menuButton = page.getByRole('button', { name: 'Change language' });
  await menuButton.focus();
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('option', { name: 'English' })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');

  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('一键');
  await expect(page.getByText('关闭 Defender 会降低这台电脑的安全性')).toBeVisible();
  await expect(page.getByRole('button', { name: '切换语言' })).toHaveAttribute('aria-expanded', 'false');

  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('一键');
  await expect(page.getByRole('link', { name: '下载(Windows)' }).first()).toHaveAttribute('href', DOWNLOAD);
});

test('escape closes the language menu without changing it', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Change language' }).click();
  await expect(page.getByRole('listbox', { name: 'Language' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Change language' })).toBeFocused();
  await expect(page.getByRole('button', { name: 'Change language' })).toHaveAttribute('aria-expanded', 'false');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
});

test('theme choice is named for the next action and survives a reload', async ({ page }) => {
  await page.goto('/');
  const toggle = page.getByRole('button', { name: 'Switch to dark theme' });
  await toggle.click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.getByRole('button', { name: 'Switch to light theme' })).toHaveAttribute('aria-pressed', 'true');
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.getByRole('button', { name: 'Switch to light theme' })).toBeVisible();
});

test('carousel follows the keyboard and does not autoplay when motion is reduced', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.clock.install();
  await page.goto('/');

  const english = page.getByRole('tab', { name: 'English' });
  await english.focus();
  await page.keyboard.press('ArrowRight');
  const chinese = page.getByRole('tab', { name: '简体中文' });
  await expect(chinese).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('#hero-slide-0')).toHaveAttribute('aria-hidden', 'true');
  await expect(page.locator('#hero-slide-1')).toHaveAttribute('aria-hidden', 'false');

  await page.clock.fastForward(6_000);
  await expect(chinese).toHaveAttribute('aria-selected', 'true');
});

test('phone viewport still shows the warning before the download', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/');
  const risk = page.getByText("Disabling Defender lowers this PC's security");
  const download = page.getByRole('link', { name: 'Download for Windows' }).first();
  await expect(page.getByRole('link', { name: 'Download', exact: true })).toBeVisible();
  await expect(risk).toBeVisible();
  const riskBox = await risk.boundingBox();
  const downloadBox = await download.boundingBox();
  expect(riskBox!.y).toBeLessThan(downloadBox!.y);
});
