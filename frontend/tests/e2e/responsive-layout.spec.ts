import { test, expect, Page } from '@playwright/test';

const viewports = [
  { name: 'desktop', width: 1440, height: 900 },
  { name: 'small-laptop', width: 1024, height: 700 },
  { name: 'tablet-portrait', width: 768, height: 1024 },
  { name: 'phone-portrait', width: 390, height: 844 },
  { name: 'phone-small', width: 320, height: 640 },
  { name: 'phone-landscape', width: 844, height: 390 },
];

async function collectLayoutIssues(page: Page) {
  return page.evaluate(() => {
    const viewport = { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight };
    const overflow = document.documentElement.scrollWidth > viewport.width + 1 || document.documentElement.scrollHeight > viewport.height + 1;
    const controls = Array.from(document.querySelectorAll<HTMLElement>(
      '.navigation-view button, .navigation-view input, .navigation-view select, .navigation-view [role="button"]'
    )).filter(el => {
      const style = getComputedStyle(el);
      const rect = el.getBoundingClientRect();
      return style.display !== 'none' && style.visibility !== 'hidden' && Number(style.opacity) > 0 && rect.width > 0 && rect.height > 0;
    });
    const offscreen = controls.flatMap(el => {
      const r = el.getBoundingClientRect();
      const tolerance = 2;
      return r.left < -tolerance || r.top < -tolerance || r.right > viewport.width + tolerance || r.bottom > viewport.height + tolerance
        ? [{ selector: el.className?.toString?.() || el.tagName.toLowerCase(), text: (el.innerText || (el as HTMLInputElement).placeholder || '').trim().slice(0, 70), rect: { left: Math.round(r.left), top: Math.round(r.top), right: Math.round(r.right), bottom: Math.round(r.bottom) } }]
        : [];
    });
    const controlCollisions: Array<Record<string, unknown>> = [];
    for (let i = 0; i < controls.length; i++) for (let j = i + 1; j < controls.length; j++) {
      const first = controls[i], second = controls[j];
      // Nested controls/labels are intentional; only compare independently positioned controls.
      if (first.contains(second) || second.contains(first)) continue;
      const a = first.getBoundingClientRect(), b = second.getBoundingClientRect();
      const w = Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left));
      const h = Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
      const overlap = w * h;
      const smaller = Math.min(a.width * a.height, b.width * b.height);
      if (smaller > 0 && overlap / smaller > 0.6) controlCollisions.push({
        first: { selector: first.className?.toString?.() || first.tagName.toLowerCase(), text: (first.innerText || (first as HTMLInputElement).placeholder || '').trim().slice(0, 60) },
        second: { selector: second.className?.toString?.() || second.tagName.toLowerCase(), text: (second.innerText || (second as HTMLInputElement).placeholder || '').trim().slice(0, 60) },
        overlapPercentOfSmallerControl: Math.round(overlap / smaller * 100),
      });
    }
    const panelSelector = '.navigation-view .home-command-center, .navigation-view .destination-command-center, .navigation-view .start-navigation-card, .navigation-view .arrival-experience, .navigation-view .nav-cockpit, .navigation-view .route-picker, .navigation-view .parking-discovery-panel, .navigation-view .map-layer-panel, .navigation-view .layers-panel';
    const panels = Array.from(document.querySelectorAll<HTMLElement>(panelSelector)).filter(el => {
      const style = getComputedStyle(el); const r = el.getBoundingClientRect();
      return style.display !== 'none' && style.visibility !== 'hidden' && Number(style.opacity) > 0 && r.width > 20 && r.height > 20;
    });
    const collisions: Array<Record<string, unknown>> = [];
    for (let i = 0; i < panels.length; i++) for (let j = i + 1; j < panels.length; j++) {
      const a = panels[i].getBoundingClientRect(), b = panels[j].getBoundingClientRect();
      const w = Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left));
      const h = Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
      const overlap = w * h;
      const smaller = Math.min(a.width * a.height, b.width * b.height);
      // Ignore small edge contact; flag substantial collisions likely to hide content.
      if (smaller > 0 && overlap / smaller > 0.55) collisions.push({
        first: panels[i].className, second: panels[j].className,
        overlapPercentOfSmallerPanel: Math.round(overlap / smaller * 100),
      });
    }
    return { viewport, overflow, offscreen, collisions, controlCollisions };
  });
}

for (const viewport of viewports) {
  test(`layout stays inside ${viewport.name} viewport (${viewport.width}x${viewport.height})`, async ({ page }, testInfo) => {
    await page.setViewportSize({ width: viewport.width, height: viewport.height });
    const response = await page.goto('/', { waitUntil: 'domcontentloaded' });
    expect(response, 'Streept should return a page response').not.toBeNull();
    expect(response!.status()).toBeLessThan(400);
    await expect(page.locator('body')).toBeVisible();
    await page.waitForTimeout(1200);
    const issues = await collectLayoutIssues(page);
    await page.screenshot({ path: testInfo.outputPath(`${viewport.name}-layout.png`), fullPage: true });
    await testInfo.attach(`${viewport.name}-layout-audit.json`, {
      body: Buffer.from(JSON.stringify(issues, null, 2)), contentType: 'application/json',
    });
    expect(issues.overflow, `Document overflowed viewport: ${JSON.stringify(issues)}`).toBe(false);
    expect(issues.offscreen, `Visible controls outside viewport: ${JSON.stringify(issues.offscreen)}`).toEqual([]);
    expect(issues.collisions, `Severe floating-panel collisions: ${JSON.stringify(issues.collisions)}`).toEqual([]);
    expect(issues.controlCollisions, `Visible controls overlap: ${JSON.stringify(issues.controlCollisions)}`).toEqual([]);
  });
}
