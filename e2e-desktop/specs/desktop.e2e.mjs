/* global $, $$, browser */
import assert from 'node:assert/strict';

describe('DJ Content Studio Desktop (WebDriver)', () => {
  it('launches the Tauri desktop shell, creates a project via modal, enters studio stages, and opens Settings', async () => {
    const heading = await $('h1');
    await heading.waitForExist({ timeout: 15000 });
    const titleText = await heading.getText();
    assert.match(titleText, /Projects/i);

    const openCreateBtn = await $('button*=New Project');
    await openCreateBtn.waitForClickable({ timeout: 10000 });
    await openCreateBtn.click();

    const projectNameInput = await $('#create-project-name');
    await projectNameInput.waitForDisplayed({ timeout: 10000 });
    await projectNameInput.setValue('WebDriver E2E Transition');

    const submitBtn = await $('button[type="submit"]');
    await submitBtn.click();

    await browser.waitUntil(
      async () => {
        const bodyText = await $('body').getText();
        return (
          bodyText.includes('WebDriver E2E Transition') &&
          bodyText.includes('1. Source Media Import')
        );
      },
      { timeout: 10000, timeoutMsg: 'Created project did not enter Stage 1 studio workspace' },
    );

    const nav = await $('nav[aria-label="Main navigation"]');
    const settingsLink = await nav.$('a*=Settings');
    await settingsLink.waitForClickable({ timeout: 5000 });
    await settingsLink.click();

    await browser.waitUntil(
      async () => {
        const h1 = await $('h1').getText();
        return /Settings/i.test(h1);
      },
      { timeout: 10000, timeoutMsg: 'Settings view did not render cleanly' },
    );

    const buttons = await $$('button');
    assert.ok(buttons.length > 0, 'Expected interactive controls in mounted Tauri window');
  });
});
