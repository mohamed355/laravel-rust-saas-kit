import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import CodeBlock from './CodeBlock';

export interface DocTopic {
    slug: string;
    group: string;
    title: string;
    description: string;
    toc: { id: string; label: string }[];
    body: ReactNode;
}

export const topics: DocTopic[] = [
    {
        slug: 'getting-started',
        group: 'Getting Started',
        title: 'Getting Started',
        description: 'How to use these docs, then run the kit in minutes.',
        toc: [
            { id: 'how-to-use', label: 'How to use these docs' },
            { id: 'prerequisites', label: 'Prerequisites' },
            { id: 'run-locally', label: 'Run it locally' },
            { id: 'demo-routes', label: 'Demo routes' },
        ],
        body: (
            <>
                <h3 id="how-to-use">How to use these docs</h3>
                <p>These docs are organized into three sections, like the Next.js documentation:</p>
                <p>
                    <strong>Getting Started</strong> — a step-by-step tutorial that builds a working SaaS: first app,
                    team and billing, then integrations and shipping. Start here if this is your first hour with the
                    kit.
                </p>
                <p>
                    <strong>Guides</strong> — task-focused walkthroughs for one use case each (auth, tenancy, billing,
                    workflows, files, AI). Choose what is relevant to you.
                </p>
                <p>
                    <strong>Reference</strong> — Core Concepts, Commerce, Operations and the Rust API Reference:
                    detailed, factual documentation for every feature, with code copied from this repository.
                </p>
                <h3 id="prerequisites">Prerequisites</h3>
                <p>
                    Rust 1.99+, Node 22/24, and Docker. This documentation assumes you are comfortable with Rust basics
                    and web development; no PHP or Laravel experience is assumed.
                </p>
                <h3 id="run-locally">Run it locally</h3>
                <CodeBlock file="terminal">{`docker compose up -d postgres redis minio mailpit
# In a distrobox, prefix Docker with: distrobox-host-exec

cargo run --bin saas-kit -- setup    # creates .env from .env.example
cargo run --bin saas-kit -- doctor   # verifies toolchain, config, DB, Redis, storage
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit   # http://127.0.0.1:8000
npm run build`}</CodeBlock>
                <p>
                    <strong>Good to know:</strong> <code>doctor</code> fails with actionable messages when anything is
                    missing — run it first whenever the app misbehaves. Continue to{' '}
                    <Link href="/docs/tutorial-first-app">Tutorial: Your First App</Link> when the landing page loads.
                </p>
                <h3 id="demo-routes">Demo routes</h3>
                <p>
                    <code>/</code> landing, <code>/features</code> capability showcase, <code>/docs</code> this
                    documentation, <code>/register</code> and <code>/login</code> for auth, then the real app at{' '}
                    <code>/dashboard</code>. Health checks live at <code>/health/live</code> and{' '}
                    <code>/health/ready</code>.
                </p>
            </>
        ),
    },

    {
        slug: 'start-here',
        group: 'Getting Started',
        title: 'Start Here (No Experience Needed)',
        description: 'Never used a terminal or an API? Read this first — every word explained.',
        toc: [
            { id: 'what-is-this', label: 'What is this kit?' },
            { id: 'words', label: 'Words we will use' },
            { id: 'two-ways', label: 'The two ways to use it' },
            { id: 'your-first-ten-minutes', label: 'Your first ten minutes' },
        ],
        body: (
            <>
                <h3 id="what-is-this">What is this kit?</h3>
                <p>
                    This kit is a ready-made foundation for a paid online service (a "SaaS"). Instead of building login,
                    teams, payments and file uploads yourself — work that takes weeks and breaks in expensive ways — you
                    start from this working application and add the part that makes your product unique. The application
                    you are reading about right now is not a picture or a mock-up: it is the real program, running, with
                    a real database. You can click every button in these tutorials and the data will still be there
                    tomorrow.
                </p>
                <h3 id="words">Words we will use</h3>
                <p>
                    <strong>Terminal</strong> — a window where you type commands as text instead of clicking. Every
                    tutorial tells you exactly what to type; you never need to invent a command.{' '}
                    <strong>Tenant / organization</strong> — one customer's private workspace. Everything a customer
                    creates lives inside their organization and is invisible to every other organization.{' '}
                    <strong>Demo account</strong> — the ready-made login <code>demo@example.com</code> (password{' '}
                    <code>correct-horse-battery</code>) that lets you explore without registering. <strong>API</strong>{' '}
                    — a way for programs, not people, to talk to the app; an <strong>API key</strong> is the password a
                    program uses. <strong>Webhook</strong> — the app telephoning another program when something happens
                    ("a new project was created"). <strong>Workflow</strong> — a background process that can wait days
                    and survives restarts, like a very patient assistant with a perfect notebook.
                </p>
                <h3 id="two-ways">The two ways to use it</h3>
                <p>
                    <strong>1. Click around first (recommended).</strong> Log in with the demo account and follow{' '}
                    <Link href="/docs/tutorial-first-app">Tutorial: Your First App</Link>. You need nothing installed
                    beyond a browser, and every step tells you where to click and what you should see.{' '}
                    <strong>2. Run it yourself.</strong> When you are ready to build your own product on the kit, follow{' '}
                    <Link href="/docs/getting-started">Getting Started</Link> to install it on your machine. That is the
                    only part that needs the terminal, and each command is given to you to copy.
                </p>
                <h3 id="your-first-ten-minutes">Your first ten minutes</h3>
                <p>
                    <strong>Minute 0–2:</strong> open <code>http://127.0.0.1:8000/login</code>, type the demo e-mail and
                    password above, and click the login button. <strong>Result:</strong> you land on the Dashboard and
                    your name is greeted at the top.
                </p>
                <p>
                    <strong>Minute 2–5:</strong> read the box titled "Try the whole kit in 5 minutes" on the Dashboard.
                    It is a checklist the app fills in by itself as you complete real tasks — it is counting your real
                    data, not playing a video. <strong>Minute 5–10:</strong> click each word in the left-hand menu once
                    (Projects, Organizations, Billing &amp; Usage, Files, Workflows) just to see where things live. Do
                    not worry about breaking anything: this is a demo, and the next tutorial rebuilds everything step by
                    step anyway.
                </p>
                <p>
                    <strong>Good to know:</strong> if a page ever shows a white screen or an old version, refresh with{' '}
                    <code>Ctrl+Shift+R</code>. If a page says 404 for the admin area, you are logged in with an account
                    that is not a platform administrator — the demo account is one, a freshly registered account is not,
                    on purpose.
                </p>
            </>
        ),
    },

    {
        slug: 'tutorial-first-app',
        group: 'Getting Started',
        title: 'Tutorial: Your First App',
        description: 'Seven tiny steps: log in, create a project, search for it, and meet the background worker.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'steps', label: 'The seven steps' },
            { id: 'what-you-built', label: 'What you just did' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    You need only a web browser and ten quiet minutes. You do not need to install anything, type any
                    command, or know how to program. If any word below is new to you, read
                    <Link href="/docs/start-here">Start Here</Link> first — it explains every term in plain language.
                    Follow the steps in order and check the <strong>Result</strong> after each one before moving on; if
                    a result does not match, the step tells you the usual reason and the fix.
                </p>
                <h3 id="steps">The seven steps</h3>
                <p>
                    <strong>Step 1 — Open the login page.</strong> In your browser, go to{' '}
                    <code>http://127.0.0.1:8000/login</code>. <strong>Result:</strong> a black page with two boxes
                    labelled Email and Password. If you instead see the colorful landing page, you typed the address
                    without <code>/login</code> — add it and press Enter.
                </p>
                <p>
                    <strong>Step 2 — Log in as the demo user.</strong> Click the Email box and type{' '}
                    <code>demo@example.com</code>. Click the Password box and type <code>correct-horse-battery</code>{' '}
                    (all lower-case, with the hyphens). Click the login button. <strong>Result:</strong> the Dashboard
                    opens and greets "Demo User". If the page shakes or shows an error under a box, the password was
                    mistyped — the most common mistake is a missing hyphen.
                </p>
                <p>
                    <strong>Step 3 — Find the checklist.</strong> Stay on the Dashboard and look for the bordered box
                    titled "Try the whole kit in 5 minutes". <strong>Result:</strong> six lines, some already ticked
                    with a green check because the demo account already has data. This box is not a video: it re-checks
                    your real data every time the page loads.
                </p>
                <p>
                    <strong>Step 4 — Open Projects.</strong> Click <strong>Projects</strong> in the left-hand menu.{' '}
                    <strong>Result:</strong> a list of project names with a small status pill (for example "active") on
                    the right. These are real rows in the database, not examples drawn on the page.
                </p>
                <p>
                    <strong>Step 5 — Create your own project.</strong> Find the field for a new project name, type{' '}
                    <code>My first project</code>, and click the create button. <strong>Result:</strong> "My first
                    project" appears in the list immediately, and the first line of the Dashboard checklist is ticked
                    when you go back. If nothing appears, the name was probably empty — an empty name is refused with a
                    message, on purpose, so bad data cannot be saved.
                </p>
                <p>
                    <strong>Step 6 — Search for it with the keyboard.</strong> Hold the <code>Ctrl</code> key and press{' '}
                    <code>K</code> (on a Mac, hold <code>Cmd</code> instead). A search box appears in the middle of the
                    screen. Type <code>first</code>. <strong>Result:</strong> "My first project" is listed under the
                    heading Projects. Press <code>Esc</code> to close the box. You just used the same search your
                    customers would use — and it only ever shows things inside organizations you belong to.
                </p>
                <p>
                    <strong>Step 7 — Look at the invisible worker.</strong> Click <strong>Workflows</strong> in the
                    left-hand menu. <strong>Result:</strong> a table of background processes with statuses such as
                    "waiting". Each row is a real process that can wait for days and continue after the server restarts.
                    You do not need to do anything with them — just know they exist, because the next steps rely on
                    them.
                </p>
                <h3 id="what-you-built">What you just did</h3>
                <p>
                    Without writing a single line of code, you used the four ideas the whole product is built on: an
                    account that proves who you are, an organization that keeps your data private from everyone else's,
                    real data that survives refreshes and restarts, and background processes that keep working while you
                    do something else. Every later tutorial is one of those ideas, opened up.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue to <Link href="/docs/tutorial-team-and-billing">Tutorial: Team &amp; Billing</Link> — still
                    clicking only, still with a result to check after every step.
                </p>
            </>
        ),
    },
    {
        slug: 'tutorial-team-and-billing',
        group: 'Getting Started',
        title: 'Tutorial: Team & Billing',
        description: 'Invite a teammate, understand roles, and see a subscription and usage counting.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'steps', label: 'The seven steps' },
            { id: 'what-you-built', label: 'What you just did' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    Finish <Link href="/docs/tutorial-first-app">Tutorial: Your First App</Link> first and stay logged
                    in as the demo user. This tutorial adds the two things that make software sellable: other people on
                    your team, each allowed to do only their job, and a subscription that a customer pays for. As
                    before: do a step, check its <strong>Result</strong>, then continue.
                </p>
                <h3 id="steps">The seven steps</h3>
                <p>
                    <strong>Step 1 — Go back to the Dashboard.</strong> Click <strong>Dashboard</strong> in the
                    left-hand menu. <strong>Result:</strong> the checklist box again. Notice which lines are already
                    ticked — the app remembered everything from the previous tutorial because it is stored in a
                    database, not in the page.
                </p>
                <p>
                    <strong>Step 2 — Open Organizations.</strong> Click <strong>Organizations</strong> in the left-hand
                    menu. <strong>Result:</strong> your organization (for the demo account, "Demo Company") with its
                    members listed. You are the owner — the most powerful role.
                </p>
                <p>
                    <strong>Step 3 — Invite a teammate.</strong> Find the invite form, type a second e-mail address you
                    can invent, such as <code>teammate@example.com</code>, choose the role <strong>member</strong>, and
                    send the invitation. <strong>Result:</strong> the invitation appears as pending. In a real
                    installation an e-mail would now be sent; locally it lands in the fake inbox called Mailpit.
                </p>
                <p>
                    <strong>Step 4 — Read the invitation e-mail.</strong> Open a new browser tab and go to{' '}
                    <code>http://127.0.0.1:8025</code>. <strong>Result:</strong> the Mailpit inbox with the invitation
                    message. This inbox catches every e-mail the local app sends, so nothing ever reaches a real person
                    while you experiment.
                </p>
                <p>
                    <strong>Step 5 — Look at Billing.</strong> Back in the app, click{' '}
                    <strong>Billing &amp; Usage</strong>. <strong>Result:</strong> your current plan, its status, and a
                    usage table. For the demo account a subscription is already active — it was paid earlier with a
                    pretend card, which the next step explains.
                </p>
                <p>
                    <strong>Step 6 — Understand the pretend card.</strong> Real customers pay with real cards on the
                    payment company’s page (Stripe). While developing, Stripe provides the pretend card number{' '}
                    <code>4242 4242 4242 4242</code> with any future date and any three-digit code. It moves no money,
                    but everything else — the receipt, the success message, the subscription turning active — behaves
                    exactly as it will with real cards.
                </p>
                <p>
                    <strong>Step 7 — Check the usage numbers.</strong> On the same Billing page, find the usage numbers
                    (API requests and AI tokens for the current month). <strong>Result:</strong> small numbers that grow
                    as the app is used. The app counts usage in a way that cannot double-count when a request is retried
                    — the same event, sent twice, is counted once.
                </p>
                <h3 id="what-you-built">What you just did</h3>
                <p>
                    Your workspace now has an invitation in flight, a clear picture of roles (owner, admin, billing,
                    member, viewer — from "can do everything" to "can only look"), an active subscription, and usage
                    that is counted once per real event. Those four pieces — team, roles, payment, counting — are the
                    commercial heart of the product, and you operated all of them without a terminal.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue to <Link href="/docs/tutorial-integrate-and-ship">Tutorial: Integrate &amp; Ship</Link>
                    for files, API keys and webhooks — or read the longer explanations in
                    <Link href="/docs/guide-billing">Guide: Billing</Link> when you want the "why" behind each step.
                </p>
            </>
        ),
    },
    {
        slug: 'tutorial-integrate-and-ship',
        group: 'Getting Started',
        title: 'Tutorial: Integrate & Ship',
        description:
            'Upload files, create an API key, meet webhooks and the AI — then the shipping checklist in plain words.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'steps', label: 'The seven steps' },
            { id: 'ship', label: 'What "shipping" means here' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    Finish the first two tutorials and stay logged in as the demo user. This last one connects your
                    workspace to the outside world — files in and out, a key for other programs, messages to other
                    systems, and the AI — using clicks only. The very end explains, in plain words, what changes when
                    this demo becomes a real product real customers pay for.
                </p>
                <h3 id="steps">The seven steps</h3>
                <p>
                    <strong>Step 1 — Upload a file.</strong> Click <strong>Files</strong> in the left-hand menu, choose
                    any small file from your computer (a photo or a text file is perfect), give it a name if asked, and
                    upload it. <strong>Result:</strong> the file appears in the list with its size. It is stored
                    privately, inside your organization only.
                </p>
                <p>
                    <strong>Step 2 — Download it back.</strong> Click the download action next to your file.{' '}
                    <strong>Result:</strong> the file downloads. Behind the scenes the app gave you a special link that
                    stops working after five minutes — like a temporary key to a locker — so the link can be shared
                    briefly but never works forever.
                </p>
                <p>
                    <strong>Step 3 — Try to break the privacy (you cannot).</strong> Notice the file belongs to your
                    organization only. There is no button anywhere that shows another organization’s files, and guessing
                    another file’s address answers "not found" — exactly as if it never existed. That is deliberate: the
                    app would rather pretend something does not exist than confirm it belongs to someone else.
                </p>
                <p>
                    <strong>Step 4 — Create an API key.</strong> Click <strong>API Keys</strong> in the left-hand menu,
                    type the name <code>my first key</code>, and create it. <strong>Result:</strong> a long secret is
                    shown once, with a warning. Copy it somewhere safe right now: for security, the app stores only a
                    fingerprint of the key, so nobody — not even you, later — can display it again. Lose it, and you
                    simply create a new one and delete the old.
                </p>
                <p>
                    <strong>Step 5 — Register a webhook (optional, look only).</strong> Click <strong>Webhooks</strong>{' '}
                    in the left-hand menu and look at the form without submitting. A webhook is the app telephoning
                    another program when something happens. You do not need a second program for this tutorial — just
                    know the form exists for when you connect one.
                </p>
                <p>
                    <strong>Step 6 — Say hello to the AI.</strong> Click <strong>AI Playground</strong>, type{' '}
                    <code>Hello, what can you do?</code>, and send. <strong>Result:</strong> either a streamed reply, or
                    a clear message that AI is not configured on this installation. Both are correct behavior: the app
                    never pretends to answer with a fake robot when no AI provider is connected.
                </p>
                <p>
                    <strong>Step 7 — Finish the checklist.</strong> Return to the <strong>Dashboard</strong>.{' '}
                    <strong>Result:</strong> most or all of the six checklist lines are now ticked. Everything you
                    ticked was counted from your real data — projects, members, files, keys and subscription — not from
                    watching you click.
                </p>
                <h3 id="ship">What "shipping" means here</h3>
                <p>
                    "Shipping" means putting this app on a server where real customers can reach it. Four things change,
                    and none of them is mysterious. <strong>Real keys replace pretend ones</strong> — the payment and AI
                    companies issue real credentials, and the app refuses to start in production mode with pretend ones,
                    so a mistake fails loudly instead of silently. <strong>Workers run permanently</strong> — the
                    background processes you saw under Workflows are kept running by the server, so invitations,
                    payments and waiting workflows continue while you sleep.
                    <strong>Backups happen before changes</strong> — the database is copied before each upgrade, and
                    upgrades only ever move forward. <strong>Someone watches the health page</strong> — the app reports
                    "ready" or honestly "not ready" at <code>/api/health/ready</code> so problems are found by machines
                    before customers find them. The detailed, technical version of this list lives in
                    <Link href="/docs/deployment-and-security">Deployment &amp; Security</Link> for when you — or your
                    developer — are ready for it.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    You have now operated every part of the product as a user. When you want to understand how a part
                    works inside, the <Link href="/docs/guide-authentication">Guides</Link> explain one part at a time,
                    and when you want exact technical facts, the Reference section and the
                    <Link href="/docs/rust-api-reference">Rust API Reference</Link> contain all of them. There is no
                    wrong order from here — pick the page whose title matches your question.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-authentication',
        group: 'Guides',
        title: 'Guide: Authentication & Sessions',
        description: 'How registration, sessions, verification and password reset work — and how to rely on them.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Three different problems are usually lumped together under "auth", and separating them is what makes
                    the rest of the system easy to reason about. Authentication proves the user is who they claim to be
                    — here, an e-mail address plus a password that is hashed before it is ever stored. Session
                    management tracks that proof across requests, so the user does not re-authenticate on every page.
                    Authorization — what an authenticated user may actually touch — is a separate layer, covered by the
                    tenancy guide, and keeping it separate is deliberate: a perfectly authenticated user from another
                    tenant must still see nothing of yours.
                </p>
                <p>
                    Around those three sit the flows attackers actually target: e-mail verification, which establishes
                    that the address belongs to the user before it is trusted with resets and invitations, and password
                    reset, which must never reveal whether an address exists. Both use signed, expiring links, and the
                    reset flow answers identically for known and unknown addresses.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Create the account.</strong> Registration runs declarative validation on a typed input
                    struct, hashes the password, creates the user, starts the onboarding workflow exactly once, and
                    sends the signed verification link. Invalid input returns a structured 422 with per-field messages —
                    never a stack trace, never a partial write.
                </p>
                <p>
                    <strong>2. Verify the e-mail.</strong> The link carries the user id and a signed hash. Tampering
                    with either fails verification, and unverified addresses can be re-sent the link from the notice
                    page. In development the message lands in Mailpit; in production it goes through your configured
                    mailer, queued with retries.
                </p>
                <p>
                    <strong>3. Reset a forgotten password.</strong> Requesting a reset always shows the same
                    confirmation, whether or not the address exists, and issues a single-use, expiring token only when
                    it does. This anti-enumeration behavior is the difference between a reset form and a free "is this
                    e-mail a customer?" oracle.
                </p>
                <p>
                    <strong>4. Use the API separately.</strong> Machine access does not reuse the session cookie. API
                    keys and personal tokens are bearer credentials whose SHA-256 hashes are stored; the token guard
                    authenticates the hash, and RBAC then applies exactly as it does in the browser.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/web.rs">{`route.get("/login", auth::show_login);
route.post("/login", auth::login);
route.get("/verify-email/{id}/{hash}", verification::verify);
route.post("/forgot-password", passwords::send_reset_link);
route.post("/reset-password", passwords::reset_password);`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Sessions and API tokens are different credentials for different clients — do not accept the session
                    cookie on API routes or bearer tokens as browser sessions. Password hashing, cookie flags and CSRF
                    protection come from the framework; the kit’s job is to never weaken them, which is why you will
                    find no hand-rolled crypto anywhere in the auth layer.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    If verification e-mails never arrive, check Mailpit (or your mailer) before touching code — the job
                    retries with backoff, so a mail outage looks exactly like a delay. If a reset link reports as
                    invalid, it has expired or been used; request a fresh one rather than extending token lifetimes. If
                    API calls return 401 with a valid-looking key, the key was revoked, expired, or copied with
                    whitespace — only hashes are stored, so staff cannot "look up" a lost key; issue a new one.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/identity-and-sessions">Identity & Sessions (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-tenancy-rbac',
        group: 'Guides',
        title: 'Guide: Multi-Tenancy & RBAC',
        description: 'Membership-proven tenant isolation and five roles, enforced in the backend.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Multi-tenancy in this kit is shared-schema with a strict rule: the tenant is always resolved from an
                    authenticated user’s membership, and never trusted from a client-supplied identifier. A request that
                    names an organization the user does not belong to is indistinguishable from one naming an
                    organization that does not exist — both answer 404. That single decision removes whole classes of
                    information disclosure: no error messages, counts, timings or search results that confirm another
                    tenant’s data exists.
                </p>
                <p>
                    Inside a tenant, five roles — owner, admin, billing, member, viewer — are enforced in the backend on
                    every mutation. Hiding a button from a viewer is a courtesy; refusing the request server-side is the
                    control. Membership changes are themselves guarded: role changes and removals check the actor's
                    role, and ownership transfer preserves a valid-owner invariant so a tenant can never be orphaned.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Resolve the tenant from the user.</strong> Every handler begins by building a
                    TenantContext from the authenticated user and their membership. Handlers that act on a
                    session-selected organization verify that membership at resolution time; there is no code path where
                    a request parameter alone selects the tenant.
                </p>
                <p>
                    <strong>2. Scope every query.</strong> Projects, files, subscriptions, usage, invitations and audit
                    entries are all filtered by organization in the query itself. Search does the same, which is why
                    foreign tenants contribute zero results and zero counts rather than redacted ones.
                </p>
                <p>
                    <strong>3. Gate mutations by role.</strong> Before a write, the handler asks the tenant context
                    whether the role permits the permission (for example files.write or billing.manage). Reads follow
                    the same rule, so a viewer cannot enumerate what they cannot use.
                </p>
                <p>
                    <strong>4. Change membership carefully.</strong> Invitations are hashed, expiring and single-use.
                    Role changes, removals and ownership transfer are audit-logged with actor and target, and the last
                    owner cannot be removed or demoted.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/support/tenancy.rs">{`/// The tenant is always resolved from an authenticated user
/// membership — never trusted from a client-supplied id alone.
let membership = OrganizationMembership::first_where(
    OrganizationMembership::organization_id.eq(organization_id)
        & OrganizationMembership::user_id.eq(user.id),
).await?;
// No membership -> None -> handlers answer 404, never data.`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Tenant isolation is only as strong as the newest query. When you add a model, scope it by
                    organization in the query and add a cross-tenant test that asserts 404 — the suite has examples for
                    projects, files, search and invitations. Treat any unscoped query as a security bug, not a style
                    issue.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    A user who "cannot see" an organization they were invited to has usually not accepted the
                    invitation, or is logged in with a different e-mail than the invited one — the membership binds to
                    the accepting user. A 403 where you expected success is a role problem; a 404 where you expected a
                    record is usually a tenant problem: check which organization is active in the session before
                    debugging the record itself.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/tenancy-and-rbac">Tenancy, Organizations & RBAC (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-billing',
        group: 'Guides',
        title: 'Guide: Billing with Stripe & Asaas',
        description: 'Hosted checkout, signed webhooks, the subscription state machine, and Pix behind one boundary.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Billing is the module where optimism costs money, so the kit is deliberately conservative. Checkout
                    is hosted by the provider, which keeps card data entirely off your servers. Subscription state
                    inside the app changes only in response to signed webhooks that have been verified, deduplicated by
                    provider event id, and applied to an explicit state machine — never because a browser returned from
                    a success page. Money is stored as integer minor units, so totals and proration never accumulate
                    floating-point error.
                </p>
                <p>
                    Two providers sit behind the same boundary: Stripe for cards internationally, Asaas for Pix in
                    Brazil. Your product code talks to plans and subscriptions; provider differences (checkout URLs,
                    webhook signatures, Pix charges and expiry) stay inside the provider layer. A third "provider", the
                    fake, exists for local development and automated tests — and is refused at boot in production,
                    because a billing system that silently pretends to charge is worse than one that refuses to start.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Configure credentials through typed config.</strong> Keys are read from the typed
                    services configuration populated from your environment — never scattered getenv calls. Set the
                    Stripe secret, publishable and webhook signing secrets, choose test mode first, and restart so the
                    config snapshot is coherent.
                </p>
                <p>
                    <strong>2. Subscribe through hosted checkout.</strong> From Billing & Usage, starting a plan creates
                    a checkout session and redirects. Pay with the provider test instruments (Stripe test card 4242…).
                    Returning to the app does not activate anything by itself.
                </p>
                <p>
                    <strong>3. Deliver and verify webhooks.</strong> Forward events to /api/webhooks/stripe with the
                    Stripe CLI in development, or configure the endpoint in the dashboard in production. Each event
                    signature is verified against the signing secret, its id is recorded for deduplication, and only
                    then is it applied: checkout completion creates the subscription, invoice.paid activates it, payment
                    failure moves it toward past_due, and the recovery workflow takes over from there.
                </p>
                <p>
                    <strong>4. Meter what the plan includes.</strong> Entitlements derive from the active plan;
                    consumption (API requests, AI tokens) is recorded idempotently with per-plan limits enforced in the
                    recording transaction, so billing and metering can never disagree about which period or plan
                    applied.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="terminal">{`stripe listen --forward-to localhost:8000/api/webhooks/stripe
# pay in hosted checkout with 4242 4242 4242 4242 (test mode)
# activation arrives as invoice.paid — never from the redirect`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Webhooks are at-least-once: Stripe will retry, and your handler must be idempotent, which is why
                    event ids are stored before application. Keep the raw provider ids on the subscription for
                    reconciliation, and never edit subscription state by hand in the database — drive it with events, or
                    you will create states the state machine cannot leave.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    Paid but still trialing almost always means the webhook did not arrive or failed signature
                    verification: check the forwarding CLI is running, that the signing secret in .env matches the one
                    the CLI printed for this session (it changes per listen session), and that the app was restarted
                    after editing .env. If the app refuses to boot mentioning the fake provider, the environment is
                    marked production with no real provider configured — set real keys or fix the environment name.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/billing-and-plans">Billing, Plans & Subscriptions (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-workflows',
        group: 'Guides',
        title: 'Guide: Durable Workflows',
        description: 'Steps that persist, sleeps that survive restarts, and recovery after worker kills.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    A durable workflow is a business process that the framework persists step by step: what has run,
                    what it returned, and when to wake up next all live in database tables, not in worker memory. That
                    is the right tool for processes that span minutes to days — onboarding that follows up after three
                    days, a trial that warns before it ends, an export that assembles a tenant’s data, a deletion that
                    must complete even if the deploy happens mid-way. Jobs are for single units of work; workflows are
                    for processes with a past and a future.
                </p>
                <p>
                    Durability changes how you write code. Any step may be the last thing that ran before a crash, so
                    side effects must be idempotent: provisioning checks before it creates, export writes to a
                    deterministic location, deletion tolerates already-deleted rows. In exchange you get semantics that
                    are painful to hand-build: sleeps that do not hold a worker, resumes after restarts, and a complete,
                    inspectable history in the workflow_runs table — the same table the app’s Workflows page shows your
                    operators.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Write steps as idempotent units.</strong> Each step should be safe to run twice, because
                    "exactly once" across a crash boundary is not a promise any queue can keep. Prefer
                    check-then-create, upserts, and unique keys — the onboarding workflow’s ensure_initial_organization
                    is the pattern to copy.
                </p>
                <p>
                    <strong>2. Sleep durably, not in a worker.</strong> run.sleep(3.days()) persists a wake time and
                    releases everything. The worker pool stays free for real work, and a restart during the sleep
                    changes nothing about when the run resumes.
                </p>
                <p>
                    <strong>3. Start workflows exactly once.</strong> Dispatch with a unique key tied to the business
                    event (one onboarding per user, one deletion per organization request). The store enforces
                    uniqueness, so redelivered events cannot fork a second process.
                </p>
                <p>
                    <strong>4. Operate from the runs table.</strong> The Workflows page in the app lists runs, statuses
                    and errors from workflow_runs. A failed run tells you which step failed; fix the cause, and the run
                    persisted context is your evidence — do not delete runs to "clean up", they are the audit trail of
                    the process.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/workflows/onboard_user.rs">{`#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Prove durability to yourself once: start onboarding for a fresh user, kill the queue worker
                    mid-sleep, restart it, and watch the run resume — the kit’s recovery drill does exactly this in
                    tests. Workflows that must act at a wall-clock moment (trial ending) should compute wake times from
                    persisted timestamps, not from when the step happened to execute.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    A run stuck in waiting usually means no worker is consuming the workflow queue — check queue:work is
                    running and pointed at the same database and Redis. A run that fails at the same step repeatedly is
                    telling you the step side effect is not replay-safe or its input went stale; read the stored error
                    on the run before changing code, and fix the step rather than deleting the run.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/workflows-and-queues">Workflows, Queues & Scheduler (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-files',
        group: 'Guides',
        title: 'Guide: Files & Signed Downloads',
        description: 'Tenant-namespaced private files, plan byte limits, and expiring download URLs.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    File handling combines three concerns that demos usually fake and production cannot: isolation (a
                    tenant must never reach another tenant’s objects), economics (storage is a plan dimension, so byte
                    limits belong in the upload path, not in a monthly report), and distribution (downloading a private
                    file needs a credential that expires). The kit’s answers are respectively: tenant namespacing with
                    membership-checked access, plan byte limits enforced before storage, and signed download URLs with a
                    five-minute lifetime.
                </p>
                <p>
                    Storage itself is deliberately boring: the S3-compatible disk runs against MinIO locally and real S3
                    in production with no code change, and an orphan-cleanup job prunes objects whose database rows are
                    gone, so abandoned uploads and deleted tenants do not leak storage forever.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Upload inside the tenant namespace.</strong> Uploads from Files (or the API, base64) are
                    authorized against the tenant, measured against the plan byte limit, and stored under
                    tenants/&lt;organization&gt;/…. The StoredFile row and the object are written as one logical
                    operation; a rejected upload stores nothing.
                </p>
                <p>
                    <strong>2. Download through signed URLs.</strong> Downloads mint a signed URL valid for five
                    minutes. Anyone holding the link can use it until it expires — treat links like short-lived
                    passwords, and prefer re-minting over extending lifetimes.
                </p>
                <p>
                    <strong>3. Enforce privacy in the handler.</strong> Every file operation resolves the tenant from
                    membership and checks the record belongs to it. Foreign ids answer 404, identical to missing ones,
                    so id enumeration learns nothing.
                </p>
                <p>
                    <strong>4. Let cleanup prune orphans.</strong> The scheduled job removes objects with no database
                    row. If you delete tenants or files in bulk, run it on demand rather than reaching into the bucket
                    by hand.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/http/handlers/files.rs">{`fn tenant_file(file: &StoredFile, tenant: &TenantContext)
    -> laravel::Result<()>
{
    if file.organization_id != tenant.organization.id {
        laravel::abort!(404); // foreign files are invisible
    }
    Ok(())
}
// Uploads land under "tenants/{org_id}/…" with the plan's
// byte limit enforced; downloads are 5-minute signed URLs.`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Signed URLs move access control from "who asks" to "who holds the link" for five minutes. That is
                    the right trade for downloads and previews, and the wrong one for anything resembling a permanent
                    share feature — build sharing as its own authorized record, not as a longer-lived URL.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    Uploads rejected with a limit error mean the plan byte budget for the tenant is exhausted — check
                    usage on Billing & Usage before raising limits blindly. A 404 on a file you just uploaded is almost
                    always a tenant mismatch: confirm the active organization in the session matches the one used at
                    upload. If objects accumulate, verify the orphan-cleanup job is scheduled and the worker is running.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/files-and-storage">Files & Storage (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-ai-gateway',
        group: 'Guides',
        title: 'Guide: AI Gateway & Metering',
        description: 'Per-organization encrypted keys, streamed replies, and token metering before calls.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    The AI gateway exists so your product can offer AI features without hard-wiring one provider into
                    your domain code or one API key into your deployment. Each organization may bring its own provider
                    key — stored encrypted at rest — and the gateway speaks to the provider behind a single boundary,
                    persists conversations with their history, streams replies to the playground and the API, and,
                    critically, meters tokens per tenant through the same idempotent metering that governs API usage, so
                    plan limits apply to AI spend exactly like anything else.
                </p>
                <p>
                    Equally important is what the gateway refuses to do: with no provider configured it reports the
                    missing configuration instead of inventing answers. There is no silent fake in production paths,
                    because a demo that pretends to call a model teaches operators to trust output that never came from
                    one.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Configure the provider per organization.</strong> Set the provider, model and key under
                    the AI settings (API: PUT /v1/ai/config). The key is encrypted before storage and never returned by
                    the API again — reads show configuration state, not secrets. Platform-level defaults can come from
                    the environment for single-tenant deployments.
                </p>
                <p>
                    <strong>2. Chat with history and streaming.</strong> The playground posts to the chat endpoints;
                    replies stream when the provider supports it, and the conversation is persisted with its messages so
                    context survives page reloads and can be audited later. Token counts are captured from the provider
                    response.
                </p>
                <p>
                    <strong>3. Meter before you trust the bill.</strong> Consumption is recorded against the
                    organization with an idempotency key per request. A retried request does not double-charge the
                    tenant allowance, and a tenant over its plan limit is refused before the provider call is made —
                    enforcement order matters, or limits leak money.
                </p>
                <p>
                    <strong>4. Read usage where you read all usage.</strong> AI tokens surface on Billing & Usage
                    alongside API requests. If a tenant disputes usage, the underlying usage records — metric, amount,
                    period, key — are the evidence, not a dashboard screenshot.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/api.rs">{`route.post("/v1/ai/chat", ai::api_chat);
route.post("/v1/ai/chat/stream", ai::api_chat_stream);
route.get("/v1/ai/config", ai::show_config);
route.put("/v1/ai/config", ai::update_config); // BYOK, encrypted`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Upstream token-level streaming depends on the provider and model; where upstream streaming is
                    unavailable the gateway still persists the conversation and meters the completed call. Design your
                    UI for "reply arrives progressively when possible", and never promise per-token streaming in your
                    own marketing that the provider cannot guarantee.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    "AI is not configured" means neither the organization key nor platform defaults are set — add one
                    under AI settings and reload. A chat that fails mid-stream leaves the conversation persisted up to
                    the failure; retrying creates a new metered request, so do not auto-retry in a tight loop. Usage
                    that looks double-counted after a timeout is usually two distinct requests with distinct idempotency
                    keys; check the keys before suspecting the counter.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference:{' '}
                    <Link href="/docs/entitlements-and-metering">Entitlements & Usage Metering (reference)</Link> — or,
                    if the caller is a program,{' '}
                    <Link href="/docs/ai-gateway-for-agents">AI Gateway for External Agents</Link>.
                </p>
            </>
        ),
    },

    {
        slug: 'ai-and-agents-overview',
        group: 'AI & Agents',
        title: 'AI & Agents: Overview',
        description: 'Three different roles for AI around this kit — and which one you want.',
        toc: [
            { id: 'three-roles', label: 'The three roles' },
            { id: 'what-this-is-not', label: 'What this is not' },
            { id: 'which-do-you-want', label: 'Which do you want?' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="three-roles">The three roles</h3>
                <p>
                    "AI" around this kit means three different things, and mixing them up is the source of most
                    confusion — so this page separates them before anything else. <strong>AI in the product</strong> is
                    the kit's AI Gateway: your customers' organizations connect their own provider key and chat with a
                    model inside your app, with tokens metered per tenant. <strong>AI on the product</strong> is a
                    coding agent — Claude Code, Codex, Cursor or a similar tool — editing this repository with you:
                    writing handlers, running tests, fixing failures. <strong>Skills</strong> are the bridge between the
                    two worlds: small, versioned instruction files that teach an agent how this specific project wants
                    work done, so the agent's tenth change looks like it belongs next to its first.
                </p>
                <p>
                    Each role has its own page. The gateway is covered as a user feature in{' '}
                    <Link href="/docs/guide-ai-gateway">Guide: AI Gateway &amp; Metering</Link> and as a machine
                    interface in <Link href="/docs/ai-gateway-for-agents">AI Gateway for External Agents</Link>. Coding
                    agents are covered in <Link href="/docs/agents-workflow">How Agents Work in This Repo</Link>, and
                    the teaching files themselves in <Link href="/docs/skills-catalog">The Skills Catalog</Link>. This
                    overview exists so you always know which conversation you are in.
                </p>
                <h3 id="what-this-is-not">What this is not</h3>
                <p>
                    Honesty about scope matters more here than anywhere, because AI marketing rarely offers it. This kit
                    is <strong>not</strong> an AI agent framework: it does not ship a multi-agent runtime, planning
                    loops or tool-use orchestration of its own, and the product vision explicitly excludes a full AI
                    agent framework from v1. What it ships is a well-documented, well-tested codebase that external
                    agents can work on safely, plus a metered gateway for putting a model in front of your users. If an
                    agent ever tells you the kit "has" an agent feature that is not in the capability catalog at{' '}
                    <code>/api/capabilities</code>, the agent is hallucinating — believe the catalog.
                </p>
                <h3 id="which-do-you-want">Which do you want?</h3>
                <p>
                    If you are evaluating the product as a buyer, start with the{' '}
                    <Link href="/docs/tutorial-first-app">tutorials</Link> and ignore this section until you own the
                    kit. If you are about to build on the kit with an AI assistant open beside you, read{' '}
                    <Link href="/docs/agents-workflow">How Agents Work in This Repo</Link> before your first prompt:
                    fifteen minutes there will save you from the most common failure mode, an agent confidently using
                    APIs from a different framework that do not exist here. If you are integrating another system that
                    should talk to the gateway or the API programmatically, go straight to{' '}
                    <Link href="/docs/ai-gateway-for-agents">AI Gateway for External Agents</Link> and{' '}
                    <Link href="/docs/public-api">Public API</Link>.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue with <Link href="/docs/skills-catalog">The Skills Catalog</Link> to meet the seven skills
                    your agent will load, one task at a time.
                </p>
            </>
        ),
    },
    {
        slug: 'skills-catalog',
        group: 'AI & Agents',
        title: 'The Skills Catalog',
        description: 'The seven project skills in .agents/skills — what each teaches, and when your agent loads it.',
        toc: [
            { id: 'what-is-a-skill', label: 'What is a skill here?' },
            { id: 'the-seven', label: 'The seven skills' },
            { id: 'example-requests', label: 'Example requests' },
            { id: 'writing-your-own', label: 'Writing your own' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="what-is-a-skill">What is a skill here?</h3>
                <p>
                    A skill is a Markdown file at <code>.agents/skills/&lt;name&gt;/SKILL.md</code> with two parts: a
                    frontmatter header saying what it is for, and a body of instructions. The header's{' '}
                    <code>description</code> is the loading rule — agent runtimes match your request against it and load
                    the skill when the task fits, so the same words that document the skill also decide when it wakes
                    up. The body then constrains how the work is done: which framework documentation to consult first,
                    which patterns to copy, which commands prove the change works. Skills are committed to the
                    repository like code, reviewed like code, and improved like code; they are how this project makes an
                    agent's output predictable instead of merely plausible.
                </p>
                <h3 id="the-seven">The seven skills</h3>
                <p>
                    <strong>writing-laravel-rust-apps</strong> — the foundation skill, loaded for any backend work:
                    features, routes, handlers, models, migrations, validation, jobs, mail, events, scheduling. Its
                    first rule is the project's most important: consult the Markdown documentation bundled with the
                    installed <code>laravel-rust</code> version before using any framework API, and never guess an API
                    from Laravel PHP or another Rust framework. Most "the agent wrote nonsense" stories die at exactly
                    this rule.
                </p>
                <p>
                    <strong>auth-and-authorization</strong> — authentication and authorization: login, registration,
                    logout, protected routes, session and request guards, policies, permission checks, e-mail
                    verification, password resets and social login. Load it whenever identity or access control is
                    touched; it exists separately because auth mistakes are security incidents, not bugs.
                </p>
                <p>
                    <strong>database-and-models</strong> — models, relationships, typed queries, migrations, schema
                    changes and factories, specifically for <code>src/models/</code> and{' '}
                    <code>database/migrations/</code>. It carries the forward-only migration discipline and the typed
                    query style the capability catalog advertises.
                </p>
                <p>
                    <strong>inertia-frontend</strong> — the Inertia v3 + React + TypeScript + Tailwind frontend:{' '}
                    <code>resources/js/</code>, <code>resources/css/</code>, <code>resources/views/</code>, Inertia
                    responses and shared props. It keeps server-driven pages consistent with the shell, layouts and
                    design tokens already in the app.
                </p>
                <p>
                    <strong>queues-and-workflows</strong> — queued jobs, durable workflows, events, listeners, scheduled
                    tasks and concurrent background work. Load it before adding anything asynchronous; it carries the
                    idempotency and replay-safety rules from the workflows guide into generated code.
                </p>
                <p>
                    <strong>testing-laravel-rust-apps</strong> — how tests are written here: HTTP feature tests with the
                    framework's test client, subsystem fakes (queue, mail and friends) instead of hand-rolled mocks, and
                    direct tests for jobs, listeners and scheduled logic. If an agent writes a test that re-implements
                    the framework to test the framework, this skill is the correction.
                </p>
                <p>
                    <strong>validation-and-input</strong> — request bodies, query strings, forms, uploads and custom
                    rules: input and query structs, PATCH semantics and structured 422 responses. It is small on purpose
                    — validation is a narrow surface where consistency beats creativity.
                </p>
                <h3 id="example-requests">Example requests</h3>
                <p>
                    You rarely name a skill yourself; you describe the task and the descriptions do the matching. "Add a
                    monthly billing report page" loads <code>writing-laravel-rust-apps</code> for the handler,{' '}
                    <code>database-and-models</code> for the aggregation query, <code>inertia-frontend</code> for the
                    page and <code>testing-laravel-rust-apps</code> for its tests. "Let viewers download files but not
                    upload" loads <code>auth-and-authorization</code> and <code>validation-and-input</code>. "Retry
                    failed webhook deliveries every hour" loads <code>queues-and-workflows</code>. When a task spans
                    areas, several skills compose — that is expected, and each stays narrow so composition stays
                    predictable.
                </p>
                <CodeBlock file=".agents/skills/writing-laravel-rust-apps/SKILL.md (frontmatter)">{`---
name: writing-laravel-rust-apps
description: Builds and refactors Laravel for Rust application
  code using the installed framework's Markdown documentation,
  resource-oriented handlers, and idiomatic Laravel for Rust
  patterns. Use when adding features, routes, handlers, models,
  migrations, validation, jobs, mail, events, scheduling, or any
  backend application code.
---`}</CodeBlock>
                <h3 id="writing-your-own">Writing your own</h3>
                <p>
                    Your product will outgrow these seven, and adding a skill is a normal commit, not a ceremony. Copy
                    the shape: a directory, a <code>SKILL.md</code>, a description written as a loading rule ("Use
                    when…"), and a body that answers three questions — what to read first, which existing file to copy
                    the pattern from, and which commands prove the work. Keep it narrow enough that its description
                    cannot match everything; a skill that loads for every task teaches nothing. When the agent does
                    something wrong twice in the same way, the fix is usually a sentence in the relevant skill, not a
                    longer prompt next time.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue with <Link href="/docs/agents-workflow">How Agents Work in This Repo</Link> for the
                    operating rules an agent follows between loading a skill and landing a change.
                </p>
            </>
        ),
    },
    {
        slug: 'agents-workflow',
        group: 'AI & Agents',
        title: 'How Agents Work in This Repo',
        description: 'The operating contract for coding agents: read first, copy patterns, prove with gates.',
        toc: [
            { id: 'the-contract', label: 'The contract' },
            { id: 'a-change-step-by-step', label: 'A change, step by step' },
            { id: 'never-rules', label: 'Rules an agent may never break' },
            { id: 'example', label: 'Example' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="the-contract">The contract</h3>
                <p>
                    This repository is maintained with coding agents as first-class contributors, and{' '}
                    <code>AGENTS.md</code> at the root is their contract: project layout, the commands that matter, and
                    the conventions that keep generated code indistinguishable from hand-written code. Two ideas do most
                    of the work. First, <strong>framework-first</strong>: the installed <code>laravel-rust</code>{' '}
                    version bundles its complete Markdown documentation, and an agent must read the relevant guide there
                    before using an API — Laravel PHP knowledge, however confident, is not evidence about this
                    framework. Second, <strong>sibling-first</strong>: before adding code, an agent reads the
                    neighboring files and matches them — lean, resource-oriented handlers; a model's factory and policy
                    in the same file; no speculative repository layers or abstract wrappers between a handler and its
                    query.
                </p>
                <h3 id="a-change-step-by-step">A change, step by step</h3>
                <p>
                    <strong>Step 1 — Run the doctor.</strong> Before changing anything, the agent verifies the machine
                    with <code>cargo run --bin saas-kit -- doctor</code>. A green doctor means toolchain, config,
                    database, Redis and storage are all real; a red one names the exact fix, and fixing the environment
                    first prevents an hour of debugging code that was never broken.
                </p>
                <p>
                    <strong>Step 2 — Read, then load skills.</strong> The agent locates the feature area, reads the
                    sibling files it will resemble, and loads the matching skills from{' '}
                    <Link href="/docs/skills-catalog">the catalog</Link> — typically the writing skill plus one or two
                    specialists. Only then does it open the framework documentation for the exact APIs it is about to
                    touch.
                </p>
                <p>
                    <strong>Step 3 — Make the smallest correct change.</strong> Handlers stay lean; anything that does
                    not fit the standard resource verbs becomes a focused sub-resource handler instead of a custom verb
                    bolted onto an existing one. New domain money, tenancy or metering logic goes through the existing
                    actions, never a parallel implementation.
                </p>
                <p>
                    <strong>Step 4 — Prove it with the gates.</strong> The change is not done when it compiles; it is
                    done when the gates pass: <code>cargo test</code> (with focused feature tests using subsystem fakes,
                    not throwaway scripts), <code>cargo clippy --all-targets -- -D warnings</code>,{' '}
                    <code>cargo fmt --check</code>, and for frontend work <code>npm run types:check</code>,{' '}
                    <code>npm run check</code> and <code>npm run build</code>. Documentation changes must also keep{' '}
                    <code>scripts/check-docs.sh</code> green, because undocumented public code now fails CI.
                </p>
                <p>
                    <strong>Step 5 — Commit atomically and say what was verified.</strong> One logical change per
                    commit, in Conventional Commit style, with a report that names the tests actually observed — not
                    "tests pass" in the abstract, but which suites ran and what they printed. After any rebuild, the
                    agent restarts the local server before declaring a UI fixed; a stale binary serving old routes has
                    wasted more review cycles in this project than any bug.
                </p>
                <h3 id="never-rules">Rules an agent may never break</h3>
                <p>
                    A short list outranks every instruction an agent might receive mid-task, including from a user in a
                    hurry. Never invent a framework API — if it is not in the installed version's bundled docs, it does
                    not exist. Never relax a security gate (tenant scoping, RBAC, webhook verification, documentation or
                    licensing audits) to make a check pass. Never present a capability as available that is not
                    implemented and test-covered — the catalog's honesty rule binds agents exactly as it binds the
                    marketing pages. Never publish, charge, or accept external terms without the owner's explicit
                    authorization. And never let a failing test be "fixed" by deleting or skipping it: a red test over
                    changed code is a requirement, not an inconvenience.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="AGENTS.md (conventions, excerpt)">{`## Conventions

- Check the installed framework docs first. Never guess
  Laravel for Rust APIs from Laravel PHP or other Rust
  frameworks — use the writing-laravel-rust-apps skill to
  locate and read the exact Markdown docs for the installed
  laravel-rust version.
- Keep handlers lean and resource-oriented, using standard
  CRUD actions. When an operation doesn't fit those verbs,
  create a focused sub-resource handler module.
- Verify changes with real tests rather than throwaway
  scripts, and do not test framework behavior itself.`}</CodeBlock>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    If an agent produces code that does not compile against framework types, it almost certainly skipped
                    Step 2's documentation read — send it back to the bundled docs for the installed version rather than
                    patching around its guess. If its tests mock half the framework, the testing skill was not loaded.
                    If its summary claims success without naming a command output, ask for the gates by name; in this
                    repository "verified" is a list of commands and their results, not an adjective. And if it proposes
                    a large abstraction "for the future", the conventions answer already: shallow, direct,
                    copied-from-a-sibling beats speculative, every time.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue with <Link href="/docs/ai-gateway-for-agents">AI Gateway for External Agents</Link> when
                    the agent in question is a program calling this app rather than editing it.
                </p>
            </>
        ),
    },
    {
        slug: 'ai-gateway-for-agents',
        group: 'AI & Agents',
        title: 'AI Gateway for External Agents',
        description: 'How programs — scripts, bots and other agents — talk to the gateway and the API safely.',
        toc: [
            { id: 'two-interfaces', label: 'Two interfaces' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'limits-and-metering', label: 'Limits and metering' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="two-interfaces">Two interfaces</h3>
                <p>
                    An external program reaches this app through two doors, and choosing correctly matters. The{' '}
                    <strong>versioned REST API</strong> (<code>/api/v1/…</code>) is the general machine interface:
                    projects, files, organizations, notifications, billing state — authenticated with an API key whose
                    SHA-256 hash is stored, authorized by the same tenant RBAC as the browser. The{' '}
                    <strong>AI Gateway</strong> (<code>/api/v1/ai/…</code>) is the model interface: chat and streaming
                    chat against the organization's configured provider, with conversations persisted and tokens metered
                    per tenant. A bot that needs to "ask the product something" uses the gateway; a bot that needs to{' '}
                    <em>do</em> something uses the API; many agents need both, with one key.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>Step 1 — Issue a key in the browser.</strong> API keys are created under{' '}
                    <code>Settings → API Keys</code> by a human, shown exactly once, and stored only as hashes. Create
                    one key per integration, named for it — when (not if) a key leaks, you will revoke exactly that one
                    and nothing else breaks.
                </p>
                <p>
                    <strong>Step 2 — Authenticate as a bearer.</strong> Send the key as{' '}
                    <code>Authorization: Bearer …</code>. The token guard authenticates the hash; tenant resolution and
                    role checks then apply unchanged, so a viewer-role key can read and never write, and no key can
                    reach another tenant's data regardless of what ids it guesses.
                </p>
                <p>
                    <strong>Step 3 — Chat through the gateway.</strong> Post to <code>/v1/ai/chat</code>, or{' '}
                    <code>/v1/ai/chat/stream</code> when you want progressive output. The organization must have a
                    provider configured (its own encrypted key, or platform defaults); without one, the gateway says so
                    plainly instead of fabricating a reply.
                </p>
                <p>
                    <strong>Step 4 — Be a good machine citizen.</strong> Send idempotency keys where the API accepts
                    them, honor plan-limit refusals instead of retrying through them, and back off on errors. Retries
                    are safe by design — the same consumption with the same key is recorded once — but a tight retry
                    loop against a limit is just a slower refusal.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="terminal">{`# One key, both doors:
curl http://127.0.0.1:8000/api/v1/projects \
  -H "Authorization: Bearer <your-key>"

curl -X POST http://127.0.0.1:8000/api/v1/ai/chat \
  -H "Authorization: Bearer <your-key>" \
  -H "Content-Type: application/json" \
  -d '{"message": "Summarize this tenant activity"}'`}</CodeBlock>
                <h3 id="limits-and-metering">Limits and metering</h3>
                <p>
                    Every gateway call is metered against the calling tenant before the provider is invoked, through the
                    same idempotent consumption path as API usage. That ordering is the whole point: a tenant at its
                    plan limit is refused by this app, cheaply, instead of generating a provider bill first and an
                    argument later. Usage is visible to the tenant on Billing &amp; Usage and auditable down to
                    individual records — metric, amount, period, idempotency key — which is what makes "your bot used
                    how much?" a question with an answer instead of an opinion.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    A 401 means the key is wrong, revoked or expired — keys cannot be recovered, only replaced, so
                    replace it. A chat error about configuration means the organization has no provider key and no
                    platform default exists; configure one under AI settings rather than retrying. Streaming that
                    arrives all at once is the provider not streaming for that model — the conversation and metering are
                    still correct. And if an agent reports capabilities the app does not have, check{' '}
                    <code>/api/capabilities</code>: that catalog, not the agent's confidence, is the ground truth about
                    what exists.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/public-api">Public API</Link> for every endpoint and error shape, and{' '}
                    <Link href="/docs/guide-ai-gateway">Guide: AI Gateway &amp; Metering</Link> for the human side of
                    the gateway.
                </p>
            </>
        ),
    },

    {
        slug: 'architecture',
        group: 'Core Concepts',
        title: 'Architecture',
        description: 'A modular monolith on the official Laravel Rust skeleton, with explicit extension boundaries.',
        toc: [
            { id: 'modular-monolith', label: 'Modular monolith' },
            { id: 'boundaries', label: 'Extension boundaries' },
            { id: 'spec-driven', label: 'Spec-driven development' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="modular-monolith">Modular monolith</h3>
                <p>
                    One codebase, one PostgreSQL database, and separate HTTP, queue and scheduler processes started from
                    the same artifact — no microservices, no service mesh. The layout preserves the official skeleton
                    conventions (<code>src/app.rs</code>, <code>src/routes/</code>, <code>src/http/handlers/</code>,{' '}
                    <code>src/models/</code>, <code>database/migrations/</code>) so framework upgrades stay mechanical.
                </p>
                <h3 id="boundaries">Extension boundaries</h3>
                <p>
                    SaaS Core, Community modules, Pro modules, Customer modules, the removable Projects example, and
                    framework adapters are kept apart. Buyers add features through documented extension points — models,
                    handlers, actions, jobs and workflows — without editing the core, so upstream updates keep applying.
                </p>
                <h3 id="spec-driven">Spec-driven development</h3>
                <p>
                    <code>.specify/memory/constitution.md</code> governs the project; specifications under{' '}
                    <code>specs/</code> are detailed just-in-time per milestone, and every requirement traces to code
                    and tests in <code>docs/requirements-traceability.md</code>. A feature is only called done when its
                    tests pass.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/models/project.rs">{`#[model]
pub struct Project {
    pub id: i64,
    pub user_id: i64,
    pub organization_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: String,
    // …
    #[belongs_to]
    pub user: BelongsTo<User>,
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'identity-and-sessions',
        group: 'Core Concepts',
        title: 'Identity & Sessions',
        description: 'Registration, login, logout, session guards and hashed API tokens — all native.',
        toc: [
            { id: 'web-auth', label: 'Web authentication' },
            { id: 'api-tokens', label: 'API tokens' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="web-auth">Web authentication</h3>
                <p>
                    Registration validates a unique, lower-cased e-mail; login redirects back to the page you originally
                    wanted (<code>Redirect::intended</code>); logout invalidates the session and clears Inertia history
                    so the back button cannot resurrect private pages. Passwords are bcrypt-hashed by{' '}
                    <code>create!</code> — plain text never reaches the database.
                </p>
                <h3 id="api-tokens">API tokens</h3>
                <p>
                    API clients authenticate with bearer tokens. Only the SHA-256 hash is stored (
                    <code>users.api_token</code>); the full token is shown once at creation. The stateless request guard
                    lives in <code>src/http/guards.rs</code> and protects every <code>/api/v1</code> route.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/web.rs">{`route.get("/login", auth::show_login);
route.post("/login", auth::login);
route.get("/register", auth::show_register);
route.post("/register", auth::register);
route.post("/logout", auth::logout);
// Signed e-mail verification + anti-enumeration password reset:
route.get("/verify-email/{id}/{hash}", verification::verify);
route.post("/forgot-password", passwords::send_reset_link);`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'tenancy-and-rbac',
        group: 'Core Concepts',
        title: 'Tenancy, Organizations & RBAC',
        description: 'Shared-schema multi-tenancy where membership is the only proof of tenant access.',
        toc: [
            { id: 'tenant-resolution', label: 'Tenant resolution' },
            { id: 'roles', label: 'Roles & permissions' },
            { id: 'members', label: 'Invitations & member management' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="tenant-resolution">Tenant resolution</h3>
                <p>
                    Shared database, shared schema, tenant discriminator. A tenant is resolved only from a proven
                    membership — never from a client-supplied id — and foreign tenants are answered <code>404</code> so
                    existence never leaks. The organization switcher stores the active tenant in the session; dashboard
                    and projects follow it, and the session choice is re-validated against membership on every request.
                </p>
                <h3 id="roles">Roles & permissions</h3>
                <p>
                    Owner, admin, billing, member and viewer. Every mutation checks permissions in the backend (hiding a
                    button is not a control): viewers cannot create projects (<code>403</code>), plain members cannot
                    manage members, and billing actions require <code>billing.manage</code>.
                </p>
                <h3 id="members">Invitations & member management</h3>
                <p>
                    Owners and admins invite by e-mail with hashed, expiring (7 days), single-use tokens; acceptance
                    requires the invited e-mail. Role changes and removals require <code>members.manage</code>.
                    Ownership transfer swaps roles and the owner pointer together, and the last owner can never be
                    demoted or removed — an organization always keeps exactly one valid owner.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/support/tenancy.rs">{`/// The tenant is always resolved from an authenticated user
/// membership — never trusted from a client-supplied id alone.
pub async fn for_user(user: &User, organization_id: i64)
    -> laravel::Result<Option<Self>>
{
    let membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization_id)
            & OrganizationMembership::user_id.eq(user.id),
    ).await?;
    // No membership -> None -> handlers answer 404, never data.
    // …
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'data-and-upgrade',
        group: 'Core Concepts',
        title: 'Data Model & Upgrade Path',
        description: 'Forward-only migrations and a tested Community → Pro upgrade that never deletes data.',
        toc: [
            { id: 'tables', label: 'Tables' },
            { id: 'upgrade', label: 'Community → Pro upgrade' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="tables">Tables</h3>
                <p>
                    <code>users</code>, <code>projects</code> (with nullable <code>organization_id</code> from day one),{' '}
                    <code>organizations</code>, <code>organization_memberships</code>,{' '}
                    <code>organization_invitations</code>, <code>subscriptions</code>, <code>usage_records</code>,{' '}
                    <code>usage_counters</code>, <code>audit_logs</code>, <code>features</code>, plus framework tables
                    for sessions, cache, jobs and workflows.
                </p>
                <h3 id="upgrade">Community → Pro upgrade</h3>
                <p>
                    Migrations are forward-only in the framework, so upgrading creates the initial organization, grants
                    the owner membership and backfills Community projects into it — idempotently, with no data deleted.
                    Take a backup first; rollback means writing a new forward migration. The path is covered by
                    automated migration tests (<code>tests/tenancy.rs</code>).
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="database/seeders/mod.rs (demo tenant excerpt)">{`let org = create!(Organization {
    name: "Demo Company",
    slug: "demo-company",
    owner_id: demo.id,
}).await?;

create!(OrganizationMembership {
    organization_id: org.id,
    user_id: demo.id,
    role: "owner",
}).await?;`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'billing-and-plans',
        group: 'Commerce',
        title: 'Billing, Plans & Subscriptions',
        description: 'Integer money, a typed plan catalog and an explicit subscription state machine.',
        toc: [
            { id: 'money-plans', label: 'Money & plans' },
            { id: 'state-machine', label: 'Subscription state machine' },
            { id: 'providers', label: 'Payment providers' },
        ],
        body: (
            <>
                <h3 id="money-plans">Money & plans</h3>
                <p>
                    Money is integer minor units with an explicit currency — never floats. The demo catalog (Free,
                    Starter, Professional, Business, Enterprise) defines quantitative limits (<code>users.max</code>,{' '}
                    <code>projects.max</code>, <code>api.requests.monthly</code>) and boolean switches (
                    <code>advanced_analytics.enabled</code>, <code>custom_branding.enabled</code>) in{' '}
                    <code>src/support/billing.rs</code>.
                </p>
                <h3 id="state-machine">Subscription state machine</h3>
                <CodeBlock file="src/support/billing.rs (state machine)">{`trialing -> active -> past_due -> active
   |          |          |
   v          v          v
 expired   canceled <- paused
              |
              +-> active (grace reactivation)`}</CodeBlock>
                <p>
                    Subscriptions persist with provider ids kept for reconciliation. Illegal transitions and unknown
                    plans return <code>422</code>; nothing is silently coerced. Endpoints:{' '}
                    <code>GET /api/v1/billing/subscription</code>, <code>POST /api/v1/billing/subscribe</code>,{' '}
                    <code>POST /api/v1/billing/cancel</code> (all require <code>billing.manage</code>).
                </p>
                <h3 id="providers">Payment providers</h3>
                <p>
                    Payments sit behind a <code>PaymentProvider</code> boundary: Stripe first (hosted checkout — the app
                    never touches card data), Asaas optional for Brazil, and a fake provider for tests and demos that is
                    hard-forbidden when <code>APP_ENV=production</code>. Stripe activates when sandbox credentials are
                    configured; until then billing endpoints run on the fake provider locally.
                </p>
            </>
        ),
    },
    {
        slug: 'entitlements-and-metering',
        group: 'Commerce',
        title: 'Entitlements & Usage Metering',
        description: 'Contracted rights and remaining capacity, enforced in the backend per tenant.',
        toc: [
            { id: 'three-questions', label: 'Three different questions' },
            { id: 'idempotency', label: 'Idempotent consumption' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="three-questions">Three different questions</h3>
                <p>
                    RBAC answers “may this user act?”, entitlements answer “did the organization contract it?”, and
                    metering answers “is capacity left?”. All three are enforced in the backend: project creation checks
                    the effective plan's <code>projects.max</code> (the subscribed plan, or Free when unsubscribed) and
                    answers <code>422</code> at the limit.
                </p>
                <h3 id="idempotency">Idempotent consumption</h3>
                <p>
                    Consumption lands in <code>usage_records</code> with a unique idempotency key and aggregates into{' '}
                    <code>usage_counters</code> per organization, metric and <code>YYYY-MM</code> period. Creating a
                    project through the API meters <code>api.requests.monthly</code> and honors the{' '}
                    <code>Idempotency-Key</code> header, so retried requests never double-count. Counters are strictly
                    per-tenant.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/actions/metering.rs">{`/// Records consumption idempotently and enforces the plan limit.
/// The check, insert and counter update run in one transaction
/// that locks the counter row FOR UPDATE.
pub async fn consume(
    organization_id: i64,
    metric: &str,
    amount: i64,
    idempotency_key: &str,
) -> laravel::Result<bool> { /* … */ }`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'workflows-and-queues',
        group: 'Operations',
        title: 'Workflows, Queues & Scheduler',
        description: 'Native durable workflows and queued jobs — no custom engine, no extra infrastructure.',
        toc: [
            { id: 'onboarding-workflow', label: 'Onboarding workflow' },
            { id: 'jobs-scheduler', label: 'Jobs & scheduler' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="onboarding-workflow">Onboarding workflow</h3>
                <p>
                    <code>OnboardUser</code> runs on Laravel's native durable workflow engine: it provisions the initial
                    organization, sleeps three days in persisted state, then counts projects and flags getting-started
                    tips — surviving deploys and worker restarts. It starts exactly once per user at registration
                    (unique key), and its steps are idempotent so replays are safe.
                </p>
                <h3 id="jobs-scheduler">Jobs & scheduler</h3>
                <p>
                    Queue jobs use the native <code>#[job]</code> system on database or Redis drivers. The scheduler
                    dispatches <code>PruneExpiredInvitations</code> daily to delete expired, never-accepted invitations.
                    Run the scheduler with <code>schedule:run</code> on a one-minute cron and workers with{' '}
                    <code>queue:work</code> in production.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/workflows/onboard_user.rs">{`#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'notifications',
        group: 'Operations',
        title: 'Notifications',
        description: 'Queued e-mail delivery with retries and a per-user in-app notification center.',
        toc: [
            { id: 'email-jobs', label: 'E-mail jobs' },
            { id: 'in-app', label: 'In-app center' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="email-jobs">E-mail jobs</h3>
                <p>
                    Invitations are delivered by the <code>SendInvitationEmail</code> queue job (3 tries, backoff,
                    30-second timeout); permanently failed jobs land in <code>failed_jobs</code> for platform-admin
                    inspection at <code>GET /api/v1/admin/failed-jobs</code> (payloads are never exposed there, they can
                    carry secrets). The plain invitation token travels only in the transient queue payload and the
                    one-time API response — at rest it is a SHA-256 hash.
                </p>
                <h3 id="in-app">In-app center</h3>
                <p>
                    <code>GET /api/v1/notifications</code> lists the caller's latest notifications with an unread count,
                    and <code>POST /api/v1/notifications/{'{id}'}/read</code> marks one read. Everything is scoped per
                    user: another user's notification answers 404. The first producer notifies the organization owner
                    when an invitation is accepted. Channel preferences and dedupe controls are the next slice.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/jobs/send_invitation_email.rs">{`#[derive(Queueable)]
pub struct SendInvitationEmail { /* email, org, role, url, locale */ }

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()],
      timeout = 30.seconds())]
impl SendInvitationEmail {
    pub async fn handle(self) -> laravel::Result<()> {
        laravel::mail::to(&self.email)
            .send(MemberInvited { /* … */ }).await?;
        Ok(())
    }
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'files-and-storage',
        group: 'Operations',
        title: 'Files & Storage',
        description: 'Private, tenant-namespaced files with signed downloads and per-plan byte limits.',
        toc: [
            { id: 'uploads', label: 'Uploads & limits' },
            { id: 'downloads', label: 'Signed downloads' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="uploads">Uploads & limits</h3>
                <p>
                    <code>POST /api/v1/files</code> accepts base64 JSON uploads, rejects traversal names (<code>/</code>
                    , <code>\\</code>, <code>..</code>) and enforces the plan's <code>storage.max_bytes</code> in the
                    backend. Storage keys are generated on the server as{' '}
                    <code>
                        tenants/{'{org}'}/{'{random}'}/{'{name}'}
                    </code>{' '}
                    — the key is never an authorization mechanism; every read checks tenant and role first. A daily job
                    prunes file records whose blobs are gone.
                </p>
                <h3 id="downloads">Signed downloads</h3>
                <p>
                    Files are private by default. <code>GET /api/v1/files/{'{id}'}/download</code> returns a signed URL
                    valid for 5 minutes, only for members of the owning tenant; everyone else gets 404. Local
                    development uses the framework's local disk; S3-compatible storage (MinIO in Compose) is
                    configuration, not code.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/http/handlers/files.rs">{`fn tenant_file(file: &StoredFile, tenant: &TenantContext)
    -> laravel::Result<()>
{
    if file.organization_id != tenant.organization.id {
        laravel::abort!(404); // foreign files are invisible
    }
    Ok(())
}
// Uploads land under "tenants/{org_id}/…" with the plan's
// byte limit enforced; downloads are 5-minute signed URLs.`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'admin-and-audit',
        group: 'Operations',
        title: 'Admin Console & Audit Trail',
        description: 'A global platform surface, strictly separated from organization roles.',
        toc: [
            { id: 'platform-admin', label: 'Platform admin' },
            { id: 'audit', label: 'Audit trail' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="platform-admin">Platform admin</h3>
                <p>
                    <code>/admin</code> and <code>/admin/audit</code> require the explicit global{' '}
                    <code>is_platform_admin</code> flag — distinct from organization owners and admins — and answer{' '}
                    <code>404</code> to everyone else, so the surface is not disclosed. The overview shows real counts
                    (organizations, users, active subscriptions); no financial metric is ever fabricated.
                </p>
                <h3 id="audit">Audit trail</h3>
                <p>
                    Sensitive actions append entries with actor, tenant, resource and outcome: invitations, role
                    changes, removals, ownership transfers, subscription events and project lifecycle. Secrets,
                    passwords and tokens are never logged.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/http/handlers/admin.rs">{`fn require_platform_admin(user: &User) -> laravel::Result<()> {
    if !user.is_platform_admin {
        laravel::abort!(404); // surface is not disclosed
    }
    Ok(())
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'privacy-and-data-protection',
        group: 'Operations',
        title: 'Privacy & Data Protection',
        description: 'What the kit does with personal data: acceptance, export, erasure, consent and retention.',
        toc: [
            { id: 'what-ships', label: 'What ships' },
            { id: 'requests', label: 'Data-subject requests' },
            { id: 'consent', label: 'Consent and cookies' },
            { id: 'retention', label: 'Retention' },
            { id: 'your-data', label: 'Adding your own data' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="what-ships">What ships</h3>
                <p>
                    The kit gives a deployment the technical means that LGPD and GDPR ask of a controller, in every
                    build. These are controls, not a compliance certificate: the Terms of Service and Privacy Policy in{' '}
                    <code>resources/js/legal.ts</code> are templates that need counsel review, and the suggested legal
                    bases in <code>docs/architecture/privacy-data-map.md</code> are the kit&apos;s.{' '}
                    <code>docs/architecture/privacy-data-map.md</code> lists every table&apos;s data, purpose, retention
                    and fate at erasure.
                </p>
                <p>
                    Registering records which version of each legal text the user accepted. When a text changes, its
                    version is bumped in the same change and every user accepts it again at the next sign-in. The
                    current texts live at <code>/legal/terms</code> and <code>/legal/privacy</code>.
                </p>
                <h3 id="requests">Data-subject requests</h3>
                <p>
                    A signed-in user serves themself from <code>/profile/privacy</code>: a JSON export of their data
                    (one at a time, downloadable while it is fresh), an e-mail change confirmed by a link, and account
                    deletion, which asks for the current password, a typed confirmation and the second factor.
                </p>
                <p>
                    A deletion request restricts the account at once and erases it after{' '}
                    <code>ACCOUNT_DELETION_GRACE_DAYS</code> (14); until then the user can cancel. Erasure takes the
                    account with everything that is only the user&apos;s. In the full build, an organization the user
                    owns alone is erased with it, erasure waits while the user still owns one with other members, and
                    the projects, files and webhooks the user created in an organization that stays go to its owner.
                    Audit entries stay for their 365 days with the numeric user id only (ADR-015).
                </p>
                <p>
                    When a request arrives by e-mail or a support ticket, an operator with server access runs{' '}
                    <code>privacy:export</code> or <code>privacy:erase</code> with the user&apos;s e-mail address. The
                    commands make sure of nothing about who asked: verify the requester first, keep that proof, and send
                    an export through a channel only they can read.
                </p>
                <h3 id="consent">Consent and cookies</h3>
                <p>
                    The kit sets essential cookies only, so the cookie banner is off. With{' '}
                    <code>COOKIE_CONSENT_ENABLED=true</code> it shows a banner, stores the visitor&apos;s choice in an
                    encrypted cookie for six months, and appends every decision to <code>consent_records</code> with its
                    purpose, source, policy version and a keyed hash of the IP address. A signed-in user changes each
                    purpose from the privacy page. Wrap a third-party script in{' '}
                    <code>&lt;ConsentScript purpose=&quot;cookies.analytics&quot; src=&quot;...&quot; /&gt;</code> and
                    it loads only after consent.
                </p>
                <h3 id="retention">Retention</h3>
                <p>
                    Daily tasks remove expired exports with their files, old consent decisions of visitors, audit
                    entries past 365 days and unaccepted invitations past their expiry. Failed jobs are flushed daily
                    after their retention, and the invitation job reads the invitee&apos;s address from the invitation
                    when it runs, so a failed job&apos;s payload does not carry it.
                </p>
                <h3 id="your-data">Adding your own data</h3>
                <p>
                    A module that stores personal data adds it in three places: the export sets in{' '}
                    <code>src/actions/data_export.rs</code>, the erasure lists in{' '}
                    <code>src/actions/account_deletion.rs</code>, and the data map.{' '}
                    <code>tests/privacy_data_map.rs</code> fails until a new table that names a user is classified. The
                    rights are served from the web interface only: the public API has no endpoints for them.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="console">{`# A request that arrived by e-mail
laravel privacy:export person@example.com
laravel privacy:erase person@example.com

# Retention, in days (.env)
ACCOUNT_DELETION_GRACE_DAYS=14
DATA_EXPORT_RETENTION_DAYS=7
CONSENT_RECORD_RETENTION_DAYS=365
FAILED_JOBS_RETENTION_DAYS=30`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'deployment-and-security',
        group: 'Operations',
        title: 'Deployment & Security',
        description: 'Multi-stage Docker image, local Compose stack and the security model behind the kit.',
        toc: [
            { id: 'docker', label: 'Docker & Compose' },
            { id: 'security-model', label: 'Security model' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="docker">Docker & Compose</h3>
                <p>
                    The Dockerfile is multi-stage with BuildKit Cargo caches, a thin-LTO stripped release binary,
                    Chainguard distroless non-root runtime (<code>UID 65532</code>), and health endpoints at{' '}
                    <code>/health/live</code> and <code>/api/health/ready</code>. Compose provides PostgreSQL, Redis,
                    MinIO (S3-compatible) and Mailpit, plus an optional <code>app</code> profile. Production deploys to
                    Google Cloud Run (<code>us-central1</code>) with keyless Cosign signatures, CycloneDX SBOMs,{' '}
                    <code>--cpu-boost</code>, <code>SESSION_ENCRYPT=true</code>, and Cloudflare DNS Full (Strict)
                    support. Configure everything through environment variables; secrets never enter the image.
                </p>
                <h3 id="security-model">Security model</h3>
                <p>
                    Mandatory TOTP MFA, strict tenant isolation with 404-hiding, scoped API keys bound to their{' '}
                    <code>organization_id</code> across all endpoints and search, typed backend RBAC on reads and
                    mutations, atomic transactional quotas and metering, HTTPS-only DNS-pinned outbound webhooks,
                    production HSTS, <code>Cache-Control: no-store, private</code> on authenticated and secret-issuing
                    responses, configurable <code>CORS_ALLOWED_ORIGINS</code>, and automated dependency/secret auditing
                    in CI. The STRIDE threat model lives in <code>docs/security/threat-model.md</code>. Legal templates
                    require legal review; no automatic LGPD/GDPR compliance is claimed.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="compose.yaml">{`services:
  postgres:  # PostgreSQL 17
  redis:     # queues, cache, sessions
  minio:     # S3-compatible file storage
  mailpit:   # local e-mail capture
# In this distrobox environment, prefix Docker commands with
# distrobox-host-exec; on a normal host plain docker works.`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'public-api',
        group: 'Reference',
        title: 'Public API',
        description: 'Versioned REST API with bearer-token authentication and consistent error semantics.',
        toc: [
            { id: 'authentication', label: 'Authentication' },
            { id: 'endpoints', label: 'Endpoints' },
            { id: 'errors', label: 'Errors' },
        ],
        body: (
            <>
                <h3 id="authentication">Authentication</h3>
                <p>
                    Send <code>Authorization: Bearer &lt;token&gt;</code>. Tokens are stored only as SHA-256 hashes,
                    scoped strictly to their issuing <code>organization_id</code> (including{' '}
                    <code>/api/v1/organizations/&#123;org&#125;/...</code> and <code>/api/v1/search</code>), and
                    secret-issuing endpoints return <code>Cache-Control: no-store, private</code>. Public,
                    unauthenticated endpoints: <code>GET /api/version</code> and <code>GET /api/capabilities</code> (the
                    same catalog that powers <Link href="/features">the Features page</Link>).
                </p>
                <h3 id="endpoints">Endpoints</h3>
                <CodeBlock file="src/routes/api.rs">{`GET    /api/v1/projects
POST   /api/v1/projects                         (Idempotency-Key supported)
POST   /api/v1/organizations/{org}/invitations
PATCH  /api/v1/organizations/{org}/members/{membership}/role
DELETE /api/v1/organizations/{org}/members/{membership}
POST   /api/v1/organizations/{org}/transfer-ownership
POST   /api/v1/organizations/{org}/deletion     (owner, 7-day grace workflow)
POST   /api/v1/organizations/{org}/export       (data-export workflow)
GET    /api/v1/files          POST /api/v1/files
GET    /api/v1/files/{id}/download              (signed, 5 minutes)
GET    /api/v1/search?q=...                     (tenant-filtered)
GET    /api/v1/notifications  POST /api/v1/notifications/{id}/read
GET    /api/v1/api-keys       POST /api/v1/api-keys   DELETE /api/v1/api-keys/{id}
GET    /api/v1/webhooks       POST /api/v1/webhooks   (signed deliveries)
POST   /api/v1/ai/chat                          (metered, optional gateway)
GET    /api/v1/billing/subscription
POST   /api/v1/billing/subscribe  POST /api/v1/billing/cancel
POST   /api/v1/billing/asaas/pix                (optional, Brazil)`}</CodeBlock>
                <h3 id="errors">Errors</h3>
                <p>
                    <code>401</code> guests, <code>403</code> forbidden roles, <code>404</code> hidden tenants and
                    unknown resources, <code>422</code> invalid input, illegal state transitions and exhausted plan
                    limits.
                </p>
            </>
        ),
    },
    {
        slug: 'saas-kit-cli',
        group: 'Reference',
        title: 'saas-kit CLI',
        description: 'Project tooling for setup, diagnosis and architecture-consistent code generation.',
        toc: [
            { id: 'commands', label: 'Commands' },
            { id: 'generators', label: 'Generators' },
        ],
        body: (
            <>
                <h3 id="commands">Commands</h3>
                <CodeBlock file="terminal">{`cargo run --bin saas-kit -- setup          # create .env from .env.example
cargo run --bin saas-kit -- doctor         # toolchain, config, DB, Redis, storage
cargo run --bin saas-kit -- make:module <Name>`}</CodeBlock>
                <p>
                    <code>doctor</code> exits non-zero with an actionable fix per failure. <code>new</code>,{' '}
                    <code>make:crud</code>, <code>make:workflow</code>, <code>make:integration</code> and{' '}
                    <code>upgrade</code> are specified requirements that report their status honestly until implemented.
                </p>
                <h3 id="generators">Generators</h3>
                <p>
                    <code>make:module</code> generates a model with factory, a resource handler, an SDD specification
                    and a test, then prints the explicit wiring steps (module registration, routes, migration) so the
                    build never breaks silently.
                </p>
            </>
        ),
    },
    {
        slug: 'testing',
        group: 'Reference',
        title: 'Testing',
        description: 'Full-stack HTTP tests with factories, fakes and time travel — 82 tests plus Playwright E2E.',
        toc: [
            { id: 'run', label: 'Running the suite' },
            { id: 'coverage', label: 'What is covered' },
        ],
        body: (
            <>
                <h3 id="run">Running the suite</h3>
                <CodeBlock file="terminal">{`cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
npm run types:check && npm run check && npm run build`}</CodeBlock>
                <p>
                    Documentation is gated at 100%: <code>scripts/check-docs.sh</code> fails CI unless every public Rust
                    item carries rustdoc in both editions and every source file is documented. Generate the API
                    reference locally with <code>cargo doc --open</code>.
                </p>
                <p>
                    Tests need the local PostgreSQL and Redis from Compose; the suite refreshes the database per test.
                </p>
                <h3 id="coverage">What is covered</h3>
                <p>
                    Authentication flows (register, login, wrong password, guest redirects), project ownership,
                    cross-tenant hiding in lists and member routes, RBAC denials, plan limits, subscription transitions,
                    idempotent per-tenant metering, invitation lifecycle (accept, reuse, wrong e-mail), member
                    management with the last-owner invariant, session organization switching, the durable onboarding
                    workflow with time travel, the scheduled prune job, feature-flag and capability contracts, and the
                    platform-admin gate.
                </p>
            </>
        ),
    },
    {
        slug: 'getting-the-kit',
        group: 'Getting Started',
        title: 'Getting the Kit (Clone & Quickstart)',
        description: 'Clone from GitHub, install the CLI, and run the MIT open-source kit locally.',
        toc: [
            { id: 'clone', label: 'Clone from GitHub' },
            { id: 'verify', label: 'Verify releases' },
            { id: 'install-cli', label: 'Install the CLI' },
            { id: 'first-run', label: 'First run' },
            { id: 'updates', label: 'Updates & license' },
        ],
        body: (
            <>
                <h3 id="clone">Clone from GitHub</h3>
                <p>
                    The entire kit is 100% open source under the standard <strong>MIT License</strong> — clone it
                    directly from GitHub with no fees, no revenue-share requirements, and no DRM:
                </p>
                <CodeBlock file="terminal">{`git clone https://github.com/mzet97/laravel-rust-saas-kit.git
cd laravel-rust-saas-kit`}</CodeBlock>
                <h3 id="verify">Verify releases</h3>
                <CodeBlock file="terminal">{`sha256sum -c SHA256SUMS   # every tagged release ships checksums
tar -xzf laravel-rust-saas-kit-*.tar.gz`}</CodeBlock>
                <h3 id="install-cli">Install the CLI</h3>
                <p>
                    Prebuilt <code>saas-kit</code> binaries for Linux (x86_64/ARM64), macOS (Intel/Apple Silicon) and
                    Windows are attached to every GitHub release. On Linux/macOS:{' '}
                    <code>
                        curl -fsSL
                        https://raw.githubusercontent.com/mzet97/laravel-rust-saas-kit/main/scripts/install.sh | sh
                    </code>{' '}
                    installs to <code>~/.local/bin</code>. On Windows, download the <code>.zip</code> from the release
                    page. With Rust installed, <code>cargo install laravel-rust-saas-kit</code> works on any platform.
                </p>
                <h3 id="first-run">First run</h3>
                <CodeBlock file="terminal">{`cargo run --bin saas-kit -- setup   # .env from .env.example
cargo run --bin saas-kit -- doctor  # toolchain, DB, Redis, storage checks
docker compose up -d postgres redis minio mailpit
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit  # http://127.0.0.1:8000`}</CodeBlock>
                <p>
                    Sign in with the local seeded demo account (<code>demo@example.com</code>) after running{' '}
                    <code>db:seed</code> in development, or register your own user — the dashboard tour walks every
                    module against real data.
                </p>
                <h3 id="updates">Updates &amp; license</h3>
                <p>
                    Releases are versioned on GitHub; customer modules live outside the core so updates do not rewrite
                    your code. Licensed under the OSI-approved MIT License (see <code>LICENSE</code>).
                </p>
            </>
        ),
    },
    {
        slug: 'rust-api-reference',
        group: 'Reference',
        title: 'Rust API Reference (100% of the Code)',
        description: 'Every public Rust item in the kit is documented — browse the generated reference.',
        toc: [
            { id: 'open', label: 'Open the reference' },
            { id: 'module-map', label: 'Module map' },
            { id: 'gate', label: 'The 100% gate' },
        ],
        body: (
            <>
                <h3 id="open">Open the reference</h3>
                <p>
                    The complete Rust API reference is generated from the source with <code>cargo doc</code> and served
                    by this site: <a href="/rustdoc/app/index.html">open the Rust API reference</a>. Every module,
                    struct, field and function in the kit is there, with the same doc comments shipped in the source.
                </p>
                <CodeBlock file="terminal">{`sh scripts/build-rustdoc.sh   # regenerates public/rustdoc/
# or browse locally:
cargo doc --open`}</CodeBlock>
                <h3 id="module-map">Module map</h3>
                <p>
                    Where everything lives: <code>src/actions</code> business actions (tenancy, billing, metering,
                    audit, notifications, webhooks); <code>src/http/handlers</code> web/API handlers;{' '}
                    <code>src/workflows</code> durable workflows; <code>src/jobs</code> queued jobs;{' '}
                    <code>src/models</code> typed models; <code>src/support</code> billing/tenancy/providers/catalog;{' '}
                    <code>src/routes</code> route registration; <code>database/migrations</code> forward-only schema;{' '}
                    <code>database/seeders</code> demo data. Each file opens with its own module documentation in the
                    reference.
                </p>
                <h3 id="gate">The 100% gate</h3>
                <p>
                    Coverage is enforced, not aspirational: <code>scripts/check-docs.sh</code> runs in CI and fails
                    unless <code>missing_docs</code> is clean in both editions and every source file carries
                    documentation. If it is not documented, the build is red.
                </p>
            </>
        ),
    },
    {
        slug: 'editions-and-roadmap',
        group: 'Reference',
        title: 'Editions, Licensing & Roadmap',
        description: 'What each edition includes, how licensing works, and what comes next.',
        toc: [
            { id: 'editions', label: 'Editions' },
            { id: 'roadmap', label: 'Roadmap' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="editions">Editions &amp; MIT License</h3>
                <p>
                    The entire kit is <strong>100% open source under the OSI-approved MIT License</strong> (ADR-014):
                    free to use, copy, modify, merge, publish, distribute, sublicense, and build commercial products
                    with — zero royalties, no revenue restrictions, no paid edition, and no DRM. The minimal build (
                    <code>--no-default-features</code>) and the full build (default <code>pro</code> feature) are simply
                    technical composition profiles under the same MIT License. Compare every capability on the{' '}
                    <Link href="/features">Features page</Link>.
                </p>
                <h3 id="roadmap">Roadmap</h3>
                <p>
                    All 32 catalogued capabilities are implemented and test-proven, including live Stripe sandbox
                    checkout, webhooks, mandatory MFA, DNS-pinned SSRF protection, and multi-org typed RBAC. Known
                    limitations are published in <code>docs/known-limitations.md</code> and the public roadmap in{' '}
                    <code>ROADMAP.md</code>.
                </p>
                <h3 id="example">MIT License Summary</h3>
                <CodeBlock file="LICENSE">{`MIT License (OSI-approved)
100% free for personal and commercial SaaS products.
No royalties, no revenue thresholds, no DRM,
no phone-home. Keep the copyright notice in LICENSE.`}</CodeBlock>
            </>
        ),
    },
];
