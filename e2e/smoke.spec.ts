import { createHmac } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { test, expect, type Page } from '@playwright/test';

const BASE = process.env.BASE_URL ?? 'http://127.0.0.1:8000';

function totp(secret: string): string {
    const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bytes: number[] = [];
    let bits = 0;
    let value = 0;
    for (const char of secret.toUpperCase().replace(/=+$/, '')) {
        const digit = alphabet.indexOf(char);
        if (digit < 0) throw new Error('MFA setup key is not base32');
        value = (value << 5) | digit;
        bits += 5;
        if (bits >= 8) {
            bits -= 8;
            bytes.push((value >> bits) & 0xff);
            value &= (1 << bits) - 1;
        }
    }

    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000)));
    const digest = createHmac('sha1', Buffer.from(bytes)).update(counter).digest();
    const offset = digest[digest.length - 1] & 0x0f;
    return ((digest.readUInt32BE(offset) & 0x7fffffff) % 1_000_000).toString().padStart(6, '0');
}

/** Enrolls TOTP and returns the secret, for later challenges. */
async function enrollMfa(page: Page): Promise<string> {
    await expect(page.getByRole('heading', { name: 'Set up two-factor authentication' })).toBeVisible();
    const secret = await page.locator('code').first().textContent();
    if (!secret) throw new Error('MFA setup key is missing');

    await page.getByLabel('Six-digit authenticator code').fill(totp(secret));
    await page.getByRole('button', { name: 'Verify and enable MFA' }).click();
    await expect(page.getByRole('heading', { name: 'Save your recovery codes' })).toBeVisible();
    await page.getByRole('link', { name: 'Continue to dashboard' }).click();

    return secret;
}

test('landing, features and docs render', async ({ page }) => {
    await page.goto(BASE + '/');
    await expect(page.getByText('Ship your SaaS in Rust')).toBeVisible();
    await expect(page.getByText('100% Open Source (MIT License)')).toBeVisible();

    // Language selector switches the entire landing page cleanly without mixed copy.
    await page.locator('#locale').selectOption('pt-BR');
    await expect(
        page.getByRole('heading', { name: 'Lance seu SaaS em Rust. Pare de reconstruir as fundações.' }),
    ).toBeVisible();
    await expect(page.getByRole('heading', { name: '100% Open Source (Licença MIT)' })).toBeVisible();
    await expect(page.getByText('Ship your SaaS in Rust')).toHaveCount(0);

    await page.locator('#locale').selectOption('es-ES');
    await expect(
        page.getByRole('heading', { name: 'Lanza tu SaaS en Rust. Deja de reconstruir los cimientos.' }),
    ).toBeVisible();

    await page.locator('#locale').selectOption('en-US');
    await expect(page.getByText('Ship your SaaS in Rust')).toBeVisible();

    await page.goto(BASE + '/features');
    await expect(page.getByText('Every framework capability, mapped')).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Data Protection' })).toBeVisible();

    await page.goto(BASE + '/docs/billing-and-plans');
    await expect(page.getByRole('heading', { name: 'Billing, Plans & Subscriptions' })).toBeVisible();

    await page.goto(BASE + '/docs/privacy-and-data-protection');
    await expect(page.getByRole('heading', { name: 'What ships' })).toBeVisible();
    await expect(page.getByText('laravel privacy:erase person@example.com')).toBeVisible();

    // Tutorial walks end-to-end through the pager, Next.js-docs style.
    await page.goto(BASE + '/docs/getting-started');
    await expect(page.getByRole('heading', { name: 'How to use these docs' })).toBeVisible();
    await page
        .getByRole('link', { name: /Tutorial: Your First App/ })
        .last()
        .click();
    await expect(page.getByRole('heading', { name: 'Tutorial: Your First App' })).toBeVisible();
    await page
        .getByRole('link', { name: /Tutorial: Team & Billing/ })
        .last()
        .click();
    await expect(page.getByRole('heading', { name: 'Tutorial: Team & Billing' })).toBeVisible();

    // Next.js-style code examples: real file label + working Copy button.
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await page.goto(BASE + '/docs/workflows-and-queues');
    await expect(page.getByText('src/workflows/onboard_user.rs')).toBeVisible();
    await page.getByRole('button', { name: 'Copy code from src/workflows/onboard_user.rs' }).click();
    await expect(page.getByRole('button', { name: 'Copy code from src/workflows/onboard_user.rs' })).toHaveText(
        'Copied',
    );
});

test('register, dashboard and project creation flow', async ({ page }) => {
    const email = `e2e-${Date.now()}@example.com`;

    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('E2E User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('checkbox', { name: /accept/i }).check();
    await page.getByRole('button', { name: 'Create account' }).click();
    await enrollMfa(page);

    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();

    await page.goto(BASE + '/projects');
    await page.getByPlaceholder('New project name').fill('E2E Project');
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.getByText('E2E Project')).toBeVisible();
});

test('app shell navigates billing, files and settings', async ({ page }) => {
    const email = `e2e-app-${Date.now()}@example.com`;

    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('App User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('checkbox', { name: /accept/i }).check();
    await page.getByRole('button', { name: 'Create account' }).click();
    await enrollMfa(page);
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();

    await page.getByRole('link', { name: 'Billing & Usage' }).click();
    await expect(page.getByRole('heading', { name: 'Billing & Usage' })).toBeVisible();

    await page.getByRole('link', { name: 'Files' }).click();
    await expect(page.getByRole('heading', { name: 'Files' })).toBeVisible();

    await page.getByRole('link', { name: 'Workflows' }).click();
    await expect(page.getByRole('heading', { name: 'Workflows' })).toBeVisible();

    // Command palette opens with Ctrl+K and searches tenant data.
    await page.keyboard.press('Control+k');
    await expect(page.getByPlaceholder('Search projects, files, organizations…')).toBeVisible();
    await page.keyboard.press('Escape');

    await page.getByRole('link', { name: 'API Keys' }).click();
    await expect(page.getByRole('heading', { name: 'API Keys' })).toBeVisible();
    await page.getByPlaceholder('Key name (e.g. CI)').fill('e2e-key');
    await page.getByRole('button', { name: 'Create key' }).click();
    await expect(page.getByText('API key created')).toBeVisible();
});

test('privacy center exports data and withdraws a deletion request', async ({ page }) => {
    test.setTimeout(90_000);
    const email = `e2e-privacy-${Date.now()}@example.com`;

    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Privacy User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('checkbox', { name: /accept/i }).check();
    await page.getByRole('button', { name: 'Create account' }).click();
    const secret = await enrollMfa(page);
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();

    // The export carries every data set and no credential. A queue worker
    // writes it, so the page is reloaded until it is ready.
    await page.goto(BASE + '/profile/privacy');
    await page.getByRole('button', { name: 'Request export' }).click();
    const downloadLink = page.getByRole('link', { name: 'Download (JSON)' });
    await expect(async () => {
        await page.reload();
        await expect(downloadLink).toBeVisible();
    }).toPass({ timeout: 30_000 });
    const downloaded = page.waitForEvent('download');
    await downloadLink.click();
    const download = await downloaded;
    expect(download.suggestedFilename()).toBe('export.json');
    const body = readFileSync((await download.path())!, 'utf8');
    const exported = JSON.parse(body);
    expect(exported.account.email).toBe(email);
    for (const set of ['legal_acceptances', 'consents', 'preferences', 'projects', 'sessions', 'audit_log']) {
        expect(exported, `the export has no ${set} set`).toHaveProperty(set);
    }
    expect(body).not.toMatch(/password|mfa_secret|storage_key|token_hash/);

    // A deletion request needs the typed word.
    await page.locator('#deletion-current-password').fill('correct-horse-battery');
    await page.locator('#deletion-confirmation').fill('delete');
    await page.getByRole('button', { name: 'Request account deletion' }).click();
    await expect(page.getByText('Type DELETE to confirm the deletion of your account.')).toBeVisible();

    await page.locator('#deletion-confirmation').fill('DELETE');
    await page.getByRole('button', { name: 'Request account deletion' }).click();
    await expect(page.getByText('Your account will be erased. You can withdraw until then.')).toBeVisible();
    await expect(page).toHaveURL(/\/login$/);

    // Every session ended; the next one only reaches the privacy page.
    // A code from the enrollment's window is refused as a replay, so wait for the next one.
    await page.waitForTimeout(30_000 - (Date.now() % 30_000) + 1_000);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.getByLabel('Authenticator or recovery code').fill(totp(secret));
    await page.getByRole('button', { name: 'Verify', exact: true }).click();
    await expect(page).toHaveURL(/\/profile\/privacy$/);
    await expect(page.getByRole('alert').first()).toContainText('Account deletion is pending');
    await expect(page.getByRole('alert').nth(1)).toContainText('Your account will be erased on');
    await expect(page.getByRole('link', { name: 'Dashboard' })).toHaveCount(0);

    await page.goto(BASE + '/dashboard');
    await expect(page).toHaveURL(/\/profile\/privacy$/);

    // Withdrawing restores the account.
    await page.getByRole('button', { name: 'Withdraw request' }).click();
    await expect(page.getByText('Your deletion request was withdrawn.')).toBeVisible();
    await page.getByRole('link', { name: 'Dashboard' }).click();
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();
});

test('cookie banner saves a choice that the privacy page can change', async ({ page }) => {
    test.setTimeout(90_000);
    await page.goto(BASE + '/');

    // The banner exists only while COOKIE_CONSENT_ENABLED is on.
    const banner = page.getByRole('dialog', { name: 'Cookies' });
    if ((await banner.count()) === 0) {
        test.skip(true, 'COOKIE_CONSENT_ENABLED is off');
    }

    // Nothing is ticked by default: consent has to be an explicit choice.
    const analytics = banner.getByRole('checkbox', { name: /Analytics/ });
    await expect(analytics).not.toBeChecked();
    await analytics.check();
    await banner.getByRole('button', { name: 'Save choices' }).click();
    await expect(banner).toHaveCount(0);

    // The choice survives a reload, and the footer brings the banner back to change it.
    await page.reload();
    await expect(banner).toHaveCount(0);
    await page.getByRole('button', { name: 'Cookie preferences' }).click();
    await expect(banner).toBeVisible();
    await banner.getByRole('button', { name: 'Accept all' }).click();
    await expect(banner).toHaveCount(0);

    // A signed-in user changes each purpose from the privacy page, in one step either way.
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Consent User');
    await page.getByLabel('Email').fill(`e2e-consent-${Date.now()}@example.com`);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('checkbox', { name: /accept/i }).check();
    await page.getByRole('button', { name: 'Create account' }).click();
    await enrollMfa(page);
    await page.goto(BASE + '/profile/privacy');

    const purpose = page.getByRole('listitem').filter({ hasText: 'Analytics' });
    await expect(purpose).toContainText('Allowed');
    await purpose.getByRole('button', { name: 'Withdraw' }).click();
    await expect(purpose).toContainText('Not allowed');
    await purpose.getByRole('button', { name: 'Allow' }).click();
    await expect(purpose).toContainText('Allowed');

    // The browser follows: the choice made on the page is the one in effect.
    await page.goto(BASE + '/');
    await expect(page.getByRole('button', { name: 'Cookie preferences' })).toBeVisible();
    await expect(banner).toHaveCount(0);
});
