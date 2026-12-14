# Guia de publicação no Google Cloud (Cloud Run)

Guia operacional em português para publicar e operar a demonstração do
Laravel Rust SaaS Kit no Google Cloud. Estado atual: projeto `rust-saas`,
região `us-central1`, faturamento ativo. Nada aqui pede sua senha ou
chaves privadas no chat.

## 1–3. Conta, faturamento e projeto

Você já tem: conta Google autenticada no `gcloud`, projeto `rust-saas`
com faturamento ativo. Para conferir a qualquer momento:

```bash
gcloud auth list
gcloud config get-value project        # rust-saas
gcloud billing projects describe rust-saas
```

## 4–6. CLI, autenticação e APIs

```bash
gcloud --version                       # já instalado nesta máquina
gcloud services list --enabled --project=rust-saas
```

APIs necessárias (já habilitadas): `run`, `artifactregistry`,
`secretmanager`, `iamcredentials`, `sts`, `logging`, `billingbudgets`.

## 7–10. Artifact Registry, service accounts, WIF e GitHub Actions

Tudo isso é criado pelo script idempotente (pode rodar de novo sem
duplicar nada):

```bash
sh infra/gcp/scripts/setup.sh
```

Ele cria: repositório Docker `apps`, contas `saas-kit-run` (runtime, só
lê os segredos do app) e `saas-kit-deployer` (deploy), e a federação
Workload Identity que deixa o GitHub Actions se autenticar **sem chave
JSON** — restrita ao repositório `mzet97/laravel-rust-saas-kit`. As
variáveis do GitHub (`GCP_PROJECT`, `GCP_REGION`, provider e service
account) já estão configuradas no repositório.

## 11. Secret Manager

Segredos existentes: `app-key` (gerada nova para produção),
`database-url` (Neon), `stripe-secret-key` e `stripe-webhook-secret`
(chaves de **teste**). Para atualizar um valor, sem nunca imprimi-lo:

```bash
printf '%s' "NOVO_VALOR" | gcloud secrets versions add database-url --project=rust-saas --data-file=-
```

## 12. Banco de dados (Neon)

A connection string do Neon fica no segredo `database-url`. As
migrations **não** rodam na subida das instâncias: rodam num Cloud Run
Job (`laravel-rust-saas-kit-migrate`) executado pelo pipeline antes da
nova revisão receber tráfego.

## 13–15. Deploy manual e automatizado

Manual (local, para emergências), a partir da raiz do projeto:

```bash
gcloud builds submit --tag us-central1-docker.pkg.dev/rust-saas/apps/laravel-rust-saas-kit:manual .  # ou docker build/push
gcloud run jobs execute laravel-rust-saas-kit-migrate --region us-central1 --wait
gcloud run deploy laravel-rust-saas-kit --image us-central1-docker.pkg.dev/rust-saas/apps/laravel-rust-saas-kit:manual --region us-central1
```

Automatizado (o caminho normal): GitHub → Actions → **Deploy to Google
Cloud Run** → Run workflow. O pipeline valida todos os gates de segurança
(`Gitleaks`, `cargo-audit`, `cargo-deny`, `OSV-Scanner`, `Semgrep`, `Trivy`,
`actionlint`, `zizmor`), compila a imagem distroless Chainguard (`UID 65532`,
com cache BuildKit e binário release thin-LTO/stripped), envia para o Artifact
Registry na mesma região do Cloud Run (`us-central1` por padrão, evitando
erros/latência cross-region), escaneia vulnerabilidades críticas/altas, gera e
assina o SBOM CycloneDX com Cosign keyless, executa as migrations
(`/usr/local/bin/app migrate --force`), publica a nova revisão por digest
imutável (`--cpu-boost`, `TRUSTED_PROXIES=*`, `SESSION_ENCRYPT=true`,
`APP_ENV=production`, respeitando `vars.APP_URL` quando configurado) e roda
smoke tests verificando `/health/live`, `/api/health/ready` e headers de
segurança (`CSP`, `HSTS`, `Referrer-Policy`, `Permissions-Policy`).
Deploy automático a cada push na `main` está **desligado** de propósito.

## 16. URL pública

```bash
gcloud run services describe laravel-rust-saas-kit --region us-central1 --format="value(status.url)"
```

## 17. Logs

```bash
gcloud run services logs read laravel-rust-saas-kit --region us-central1 --limit 50
```

Erros 5xx e cold starts aparecem no Cloud Logging do console do projeto.

## 18. Alertas financeiros

Existe um orçamento de **R$ 50** com alertas em **R$ 5, R$ 10, R$ 25 e
R$ 50** (10/20/50/100%). Alerta **não é** bloqueio automático de
cobrança — ele avisa por e-mail; quem age é você (ver item 20). Para ver:

```bash
gcloud billing budgets list --billing-account=013696-C6A2D4-30F78B
```

## 19. Rollback

Cada deploy cria uma revisão nova sem apagar a anterior. Voltar é mover
o tráfego:

```bash
gcloud run revisions list --service laravel-rust-saas-kit --region us-central1
gcloud run services update-traffic laravel-rust-saas-kit --region us-central1 --to-revisions <REVISAO_ANTERIOR>=100
```

## 20. Remover tudo (parar qualquer cobrança)

```bash
gcloud run services delete laravel-rust-saas-kit --region us-central1
gcloud run jobs delete laravel-rust-saas-kit-migrate --region us-central1
gcloud artifacts repositories delete apps --location us-central1
gcloud secrets list --format="value(name)" | xargs -I{} gcloud secrets delete {} --quiet
```

Com `min-instances 0`, um serviço parado sem tráfego custa ~R$ 0, mas a
remoção acima elimina também registry e segredos. O banco Neon é
removido no painel do Neon.

## 21. Domínio Customizado + Cloudflare DNS (sem custo de Load Balancer)

Para servir o app no seu domínio próprio via **Cloudflare** mantendo custo ~R$ 0 no GCP (sem Cloud Load Balancer):

### Passo 1 — Verificar propriedade do domínio no Google Cloud
```bash
gcloud domains list-user-verified --project=rust-saas
# Se o domínio ainda não estiver listado, verifique via Google Search Console / Webmaster Central
# adicionando o registro TXT solicitado no DNS da Cloudflare.
```

### Passo 2 — Criar o Domain Mapping no Cloud Run (`us-central1`)
```bash
gcloud beta run domain-mappings create \
  --service laravel-rust-saas-kit \
  --domain app.seudominio.com \
  --region us-central1 \
  --project rust-saas
```
O comando exibirá o registro DNS necessário (para subdomínio: `CNAME -> ghs.googlehosted.com`; para domínio raiz/apex: registros `A` e `AAAA` do Google).

### Passo 3 — Configurar DNS na Cloudflare em 2 etapas (TLS seguro)
1. **Emissão inicial do certificado Google**: crie o registro (`CNAME` ou `A`/`AAAA`) na Cloudflare em modo **DNS Only (nuvem cinza)** e aguarde até o certificado ficar ativo:
   ```bash
   gcloud beta run domain-mappings describe --domain app.seudominio.com --region us-central1 --project rust-saas
   ```
   Aguarde `CertificateProvisioned: True` e `Ready: True`.
2. **Ativar Proxy Cloudflare (nuvem laranja)** e hardening de borda:
   - Mude o registro para **Proxied (nuvem laranja)**.
   - Em **SSL/TLS → Overview**, selecione **Full (strict)**.
   - Em **SSL/TLS → Edge Certificates**, ative **Always Use HTTPS**, **Minimum TLS Version: 1.2** e **Automatic HTTPS Rewrites**.
   - Em **Caching → Cache Rules**, crie 2 regras:
     - **Assets imutáveis do Vite**: `URI Path starts with /build/assets/` → `Eligible for cache`, Edge TTL `1 year`.
     - **Rotas dinâmicas/autenticadas/API**: respeitar `Origin` (`Cache-Control: no-store, private` já enviado pela aplicação em rotas autenticadas e segredos) ou configurar `Bypass cache`.

### Passo 4 — Atualizar variáveis do GitHub Actions e Cloud Run
```bash
gh variable set APP_URL --body "https://app.seudominio.com"
gh variable set CORS_ALLOWED_ORIGINS --body "https://app.seudominio.com"
# Opcional durante transição (aceita ambos os hosts no middleware TrustHosts):
gh variable set TRUSTED_HOSTS --body "app.seudominio.com,laravel-rust-saas-kit-owd2wt6pnq-uc.a.run.app"
```
Depois dispare novamente **Deploy to Google Cloud Run** (ou atualize as envs no serviço) e, se usar Stripe, atualize a URL do webhook no Stripe Dashboard para `https://app.seudominio.com/api/webhooks/stripe`.

### Passo 5 — Validação ponta a ponta
```bash
dig +short app.seudominio.com
curl -fsSI "https://app.seudominio.com/health/live"
curl -fsS  "https://app.seudominio.com/api/health/ready"
curl -fsSI "https://app.seudominio.com/login" | grep -iE 'strict-transport-security|content-security-policy|cache-control|cf-ray'
```

## Verificação de staging para Laravel Rust 0.3.0

Antes de promover cada revisão, compare o tempo de inatividade da conexão upstream do proxy com `SERVER_IDLE_TIMEOUT` (75 segundos por padrão). Configure o servidor acima do limite do proxy e teste uma nova requisição após o período ocioso. Verifique também os fluxos de eventos e WebSockets.

Para cada destino PostgreSQL TCP, valide a cadeia de certificados e o nome do servidor com o cliente da aplicação. Na mesma sessão execute `SELECT ssl, version, cipher FROM pg_stat_ssl WHERE pid = pg_backend_pid()` e confirme TLS. Para conexões por socket local, verifique o transporte protegido no conector Cloud SQL. Registre o resultado por destino sem credenciais.
