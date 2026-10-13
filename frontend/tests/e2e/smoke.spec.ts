import { test, expect } from '@playwright/test';

/**
 * Smoke checks and evidence collection. HTTP 5xx and failed network requests
 * are attached as evidence instead of automatically failing the UI smoke test:
 * a public routing/geocoding provider can be unavailable independently of UI.
 * Uncaught JavaScript exceptions do fail the test.
 */
test('Streept loads and captures browser/network diagnostics', async ({ page }, testInfo) => {
  const browserErrors: string[] = [];
  const failedRequests: Array<Record<string, string>> = [];
  const serverErrors: Array<Record<string, string | number>> = [];
  const consoleErrors: string[] = [];

  page.on('pageerror', error => browserErrors.push(error.stack || error.message));
  page.on('console', message => {
    if (message.type() === 'error') consoleErrors.push(message.text());
  });
  page.on('requestfailed', request => failedRequests.push({
    method: request.method(),
    url: request.url(),
    error: request.failure()?.errorText || 'unknown network failure',
  }));
  page.on('response', response => {
    if (response.status() >= 500) serverErrors.push({
      status: response.status(), method: response.request().method(), url: response.url(),
    });
  });

  const response = await page.goto('/', { waitUntil: 'domcontentloaded' });
  expect(response, 'The page navigation should return a response').not.toBeNull();
  expect(response!.status(), 'The main page should not return an HTTP error').toBeLessThan(400);
  await expect(page.locator('body')).toBeVisible();
  await expect(page.locator('body')).not.toBeEmpty();

  // Give initial map/API requests a short window to settle before attaching evidence.
  await page.waitForTimeout(2500);
  await page.screenshot({ path: testInfo.outputPath('streept-home.png'), fullPage: true });

  const diagnostics = {
    baseURL: process.env.STREEPT_BASE_URL || 'http://localhost:3000',
    pageTitle: await page.title().catch(() => ''),
    finalURL: page.url(),
    browserErrors,
    consoleErrors,
    failedRequests,
    serverErrors,
    note: 'Network/provider failures are evidence and require classification; they are not automatically proof of a Streept code defect.',
  };
  await testInfo.attach('streept-diagnostics.json', {
    body: Buffer.from(JSON.stringify(diagnostics, null, 2)),
    contentType: 'application/json',
  });
  console.log('STREEPT_DIAGNOSTICS=' + JSON.stringify(diagnostics, null, 2));

  expect(browserErrors, 'Uncaught JavaScript exceptions were recorded; inspect the attached diagnostics').toEqual([]);
});

test('frontend health endpoint responds', async ({ request }) => {
  const response = await request.get('/health');
  expect(response.status(), 'Frontend /health should respond successfully').toBe(200);
});
