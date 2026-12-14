export type Locale = 'en-US' | 'pt-BR' | 'es-ES';

export const locales: { id: Locale; label: string }[] = [
    { id: 'en-US', label: 'English' },
    { id: 'pt-BR', label: 'Português' },
    { id: 'es-ES', label: 'Español' },
];

const dict = {
    'en-US': {
        tagline: 'Build your next SaaS with Rust, without rebuilding the foundations.',
        features: 'Features',
        pricing: 'Pricing',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Join Early Access',
        viewDemo: 'View live demo',
        logIn: 'Log in',
        registerSubmit: 'Create account',
        platformAdmin: 'Platform Admin',
        adminNote: 'Global operations — requires explicit platform privileges.',
        auditLogs: 'Audit Logs',
        recentAudit: 'Recent audit activity',
        noAudit: 'No audit entries yet.',
        organizationsCount: 'Organizations',
        usersCount: 'Users',
        activeSubs: 'Active / trialing subscriptions',

        password: 'Password',
        createAccount: 'Create an account',
        alreadyRegistered: 'Already registered?',
        newHere: 'New here?',
        rememberMe: 'Remember me',
        forgotPassword: 'Forgot password',
        forgotNote: "Enter your email and we'll send you a reset link.",
        sendResetLink: 'Send reset link',
        resetPassword: 'Reset password',
        verifyEmail: 'Verify your email',
        verifyNote: 'We sent a verification link to',
        resendLink: 'Resend verification link',

        dashboard: 'Dashboard',
        welcomeBack: 'Welcome back',
        yourProjects: 'Your projects',
        manageProjects: 'Manage projects',
        noProjects: 'No projects yet.',
        createOne: 'Create one',
        organizations: 'Organizations',
        projects: 'Projects',
        projectsCountOne: '{count} project',
        projectsCountOther: '{count} projects',
        create: 'Create',
        newProjectName: 'New project name',
        exampleModule: 'Example module — removable without affecting the SaaS foundation.',
        organizationsTitle: 'Organizations',
        organizationsNote: 'Organizations you belong to. Projects are scoped to your active organization.',
        newOrganizationName: 'New organization name',
        noOrganizations: 'No organizations yet.',
        switch: 'Switch',
        active: 'active',
        profile: 'Profile',
        profileNote: 'Manage your account details and password.',
        saveProfile: 'Save profile',
        changePassword: 'Change password',
        currentPassword: 'Current password',
        newPassword: 'New password',
        confirmPassword: 'Confirm password',
        updatePassword: 'Update password',
        name: 'Name',
        email: 'Email',
        logOut: 'Log out',
        backHome: 'Home',
        backDashboard: 'Dashboard',
        language: 'Language',
        search: 'Search',
        billingUsage: 'Billing & Usage',
        files: 'Files',
        workflows: 'Workflows',
        notifications: 'Notifications',
        apiKeys: 'API Keys',
        webhooks: 'Webhooks',
        aiPlayground: 'AI Playground',
        guidedTourTitle: 'Try the whole kit in 5 minutes',
        guidedTourNote: 'Every step runs against real data in your organization. Press Ctrl+K anywhere to search.',
        tourProject: 'Create your first project',
        tourMember: 'Invite a teammate',
        tourFile: 'Upload a file (signed downloads)',
        tourApiKey: 'Create an API key (shown once)',
        tourWebhook: 'Register a webhook endpoint',
        tourSubscription: 'Start a subscription',
        confirmNewPassword: 'Confirm new password',
        languagePreference: 'Interface language',
        languageSaved: 'Language preference updated.',
        legalTerms: 'Terms of Service',
        legalPrivacy: 'Privacy Policy',
        legalDocuments: 'Legal documents',
        acceptLegalPrefix: 'I have read and accept the',
        acceptLegalJoin: 'and the',
        legalUpdateTitle: 'Please review our updates',
        legalUpdateNote: 'We updated the documents below. Accept them to continue where you left off.',
        acceptAndContinue: 'Accept and continue',
        legalTemplateNotice:
            'Template text. The operator of this application must have it reviewed by legal counsel before use.',
        legalLastUpdated: 'Last updated',
        legalDataProtectionContact: 'Data protection contact',
        legalNothingPending: 'Every document is up to date.',
        legalContinue: 'Continue',
        privacy: 'Privacy',
        privacyNote: 'Export your data, change your e-mail address or request the erasure of your account.',
        privacyExport: 'Export your data',
        privacyExportNote:
            'You receive a JSON file with the data we hold about you: account, projects, preferences, legal acceptances, consents, sessions and audit history and, where enabled, organizations, files, notifications and AI conversations.',
        privacyExportReady: 'Your export is ready.',
        privacyExportPreparing: 'Your export is being prepared. We will e-mail you when it is ready.',
        privacyExportExpires: 'Expires',
        privacyExportRequest: 'Request export',
        privacyExportDelete: 'Delete export',
        privacyExportDownload: 'Download (JSON)',
        privacyChangeEmail: 'Change e-mail',
        privacyChangeEmailNote: 'We send a confirmation link to the new address. The link is valid for 60 minutes.',
        privacyNewEmail: 'New e-mail address',
        privacySendConfirmation: 'Send confirmation link',
        privacyEmailPending: 'We sent a confirmation link to',
        privacyEmailConfirmed: 'Your e-mail address is now',
        privacyEmailInvalidLink:
            'This confirmation link is invalid or has expired. Request a new one from the privacy page.',
        privacyDeleteAccount: 'Delete account',
        privacyDeleteNote:
            'Your account is erased {grace} days after the request. Until then you can withdraw the request, and the account stays limited to this page.',
        privacyDeleteHint: 'This confirms the erasure of your account.',
        privacyTypeDelete: 'Type DELETE',
        privacyDeleteSubmit: 'Request account deletion',
        privacyBlockers: 'Resolve the following before requesting the deletion:',
        privacyDeletionPending: 'Your account will be erased on',
        privacyDeletionOverdue:
            'The deadline has passed and the erasure has not completed. Contact support if it does not finish soon.',
        privacyDeletionWithdraw: 'Withdraw request',
        privacyRestrictedNote:
            'While the request is pending, this is the only page you can use, apart from the legal documents.',
        privacyDeletionBanner:
            'Account deletion is pending. Only the privacy page is available until you withdraw the request.',
        cookieBannerTitle: 'Cookies',
        cookieBannerText:
            'Essential cookies keep this site working. With your permission, we also use optional cookies for the purposes below.',
        cookieBannerAccept: 'Accept all',
        cookieBannerReject: 'Only essential',
        cookieBannerSave: 'Save choices',
        cookiePreferences: 'Cookie preferences',
        consentAnalytics: 'Analytics',
        consentAnalyticsNote: 'Measures how the site is used.',
        consentMarketing: 'Marketing',
        consentMarketingNote: 'Supports advertising and measures campaigns.',
        privacyConsents: 'Optional cookies',
        privacyConsentsNote:
            'Your choice lasts six months and each change is recorded in your consent history. You can change it here at any time.',
        privacyConsentGranted: 'Allowed',
        privacyConsentWithdrawn: 'Not allowed',
        privacyConsentUndecided: 'No choice yet',
        privacyConsentAllow: 'Allow',
        privacyConsentWithdraw: 'Withdraw',
    },
    'pt-BR': {
        tagline: 'Construa seu próximo SaaS com Rust, sem reconstruir as fundações.',
        features: 'Recursos',
        pricing: 'Preços',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Entrar no Early Access',
        viewDemo: 'Ver a demo ao vivo',
        logIn: 'Entrar',
        registerSubmit: 'Criar conta',
        platformAdmin: 'Administração da Plataforma',
        adminNote: 'Operações globais — exige privilégios explícitos de plataforma.',
        auditLogs: 'Registros de Auditoria',
        recentAudit: 'Atividade recente de auditoria',
        noAudit: 'Nenhum registro de auditoria ainda.',
        organizationsCount: 'Organizações',
        usersCount: 'Usuários',
        activeSubs: 'Assinaturas ativas / em trial',

        password: 'Senha',
        createAccount: 'Criar uma conta',
        alreadyRegistered: 'Já tem conta?',
        newHere: 'Novo por aqui?',
        rememberMe: 'Lembrar de mim',
        forgotPassword: 'Esqueci a senha',
        forgotNote: 'Digite seu e-mail e enviaremos um link de redefinição.',
        sendResetLink: 'Enviar link de redefinição',
        resetPassword: 'Redefinir senha',
        verifyEmail: 'Verifique seu e-mail',
        verifyNote: 'Enviamos um link de verificação para',
        resendLink: 'Reenviar link de verificação',

        dashboard: 'Painel',
        welcomeBack: 'Bem-vindo de volta',
        yourProjects: 'Seus projetos',
        manageProjects: 'Gerenciar projetos',
        noProjects: 'Nenhum projeto ainda.',
        createOne: 'Criar um',
        organizations: 'Organizações',
        projects: 'Projetos',
        projectsCountOne: '{count} projeto',
        projectsCountOther: '{count} projetos',
        create: 'Criar',
        newProjectName: 'Nome do novo projeto',
        exampleModule: 'Módulo de exemplo — removível sem afetar a fundação SaaS.',
        organizationsTitle: 'Organizações',
        organizationsNote:
            'Organizações das quais você faz parte. Os projetos são escopados para a sua organização ativa.',
        newOrganizationName: 'Nome da nova organização',
        noOrganizations: 'Nenhuma organização ainda.',
        switch: 'Trocar',
        active: 'ativa',
        profile: 'Perfil',
        profileNote: 'Gerencie os dados da conta e a senha.',
        saveProfile: 'Salvar perfil',
        changePassword: 'Alterar senha',
        currentPassword: 'Senha atual',
        newPassword: 'Nova senha',
        confirmPassword: 'Confirmar senha',
        updatePassword: 'Atualizar senha',
        name: 'Nome',
        email: 'E-mail',
        logOut: 'Sair',
        backHome: 'Início',
        backDashboard: 'Painel',
        language: 'Idioma',
        search: 'Buscar',
        billingUsage: 'Cobrança e Uso',
        files: 'Arquivos',
        workflows: 'Workflows',
        notifications: 'Notificações',
        apiKeys: 'Chaves de API',
        webhooks: 'Webhooks',
        aiPlayground: 'Playground de IA',
        guidedTourTitle: 'Explore o kit completo em 5 minutos',
        guidedTourNote: 'Cada etapa usa dados reais da sua organização. Pressione Ctrl+K em qualquer tela para buscar.',
        tourProject: 'Crie seu primeiro projeto',
        tourMember: 'Convide um colega de equipe',
        tourFile: 'Envie um arquivo (downloads assinados)',
        tourApiKey: 'Crie uma chave de API (exibida uma única vez)',
        tourWebhook: 'Cadastre um endpoint de webhook',
        tourSubscription: 'Inicie uma assinatura',
        confirmNewPassword: 'Confirmar nova senha',
        languagePreference: 'Idioma da interface',
        languageSaved: 'Idioma atualizado.',
        legalTerms: 'Termos de Serviço',
        legalPrivacy: 'Política de Privacidade',
        legalDocuments: 'Documentos legais',
        acceptLegalPrefix: 'Li e aceito os',
        acceptLegalJoin: 'e a',
        legalUpdateTitle: 'Revise nossas atualizações',
        legalUpdateNote: 'Atualizamos os documentos abaixo. Aceite-os para continuar de onde parou.',
        acceptAndContinue: 'Aceitar e continuar',
        legalTemplateNotice:
            'Texto modelo. Quem opera este aplicativo deve revisá-lo com assessoria jurídica antes de usar.',
        legalLastUpdated: 'Última atualização',
        legalDataProtectionContact: 'Contato de proteção de dados',
        legalNothingPending: 'Todos os documentos estão em dia.',
        legalContinue: 'Continuar',
        privacy: 'Privacidade',
        privacyNote: 'Exporte seus dados, altere seu e-mail ou peça a eliminação da sua conta.',
        privacyExport: 'Exportar seus dados',
        privacyExportNote:
            'Você recebe um arquivo JSON com os dados que mantemos sobre você: conta, projetos, preferências, aceites legais, consentimentos, sessões e histórico de auditoria e, quando habilitados, organizações, arquivos, notificações e conversas de IA.',
        privacyExportReady: 'Sua exportação está pronta.',
        privacyExportPreparing: 'Sua exportação está sendo preparada. Enviaremos um e-mail quando estiver pronta.',
        privacyExportExpires: 'Expira em',
        privacyExportRequest: 'Pedir exportação',
        privacyExportDelete: 'Excluir exportação',
        privacyExportDownload: 'Baixar (JSON)',
        privacyChangeEmail: 'Alterar e-mail',
        privacyChangeEmailNote: 'Enviamos um link de confirmação para o novo endereço. O link é válido por 60 minutos.',
        privacyNewEmail: 'Novo e-mail',
        privacySendConfirmation: 'Enviar link de confirmação',
        privacyEmailPending: 'Enviamos um link de confirmação para',
        privacyEmailConfirmed: 'Seu e-mail agora é',
        privacyEmailInvalidLink:
            'Este link de confirmação é inválido ou expirou. Peça um novo na página de privacidade.',
        privacyDeleteAccount: 'Excluir conta',
        privacyDeleteNote:
            'Sua conta é eliminada {grace} dias após o pedido. Até lá você pode cancelar o pedido, e a conta fica limitada a esta página.',
        privacyDeleteHint: 'Isso confirma a eliminação da sua conta.',
        privacyTypeDelete: 'Digite DELETE',
        privacyDeleteSubmit: 'Pedir exclusão da conta',
        privacyBlockers: 'Resolva o seguinte antes de pedir a exclusão:',
        privacyDeletionPending: 'Sua conta será eliminada em',
        privacyDeletionOverdue:
            'O prazo terminou e a eliminação não foi concluída. Fale com o suporte se ela não terminar em breve.',
        privacyDeletionWithdraw: 'Cancelar pedido',
        privacyRestrictedNote:
            'Enquanto o pedido estiver pendente, esta é a única página disponível, além dos documentos legais.',
        privacyDeletionBanner:
            'A exclusão da conta está pendente. Só a página de privacidade está disponível até você cancelar o pedido.',
        cookieBannerTitle: 'Cookies',
        cookieBannerText:
            'Os cookies essenciais mantêm o site funcionando. Com a sua permissão, também usamos cookies opcionais para as finalidades abaixo.',
        cookieBannerAccept: 'Aceitar todos',
        cookieBannerReject: 'Só os essenciais',
        cookieBannerSave: 'Salvar escolhas',
        cookiePreferences: 'Preferências de cookies',
        consentAnalytics: 'Análise de uso',
        consentAnalyticsNote: 'Mede como o site é usado.',
        consentMarketing: 'Marketing',
        consentMarketingNote: 'Apoia a publicidade e mede campanhas.',
        privacyConsents: 'Cookies opcionais',
        privacyConsentsNote:
            'Sua escolha vale por seis meses e cada alteração fica no seu histórico de consentimento. Você pode mudá-la aqui a qualquer momento.',
        privacyConsentGranted: 'Permitido',
        privacyConsentWithdrawn: 'Não permitido',
        privacyConsentUndecided: 'Nenhuma escolha ainda',
        privacyConsentAllow: 'Permitir',
        privacyConsentWithdraw: 'Revogar',
    },
    'es-ES': {
        tagline: 'Construye tu próximo SaaS con Rust, sin reconstruir los cimientos.',
        features: 'Funciones',
        pricing: 'Precios',
        docs: 'Docs',
        demo: 'Demo',
        earlyAccess: 'Unirse al Early Access',
        viewDemo: 'Ver la demo en vivo',
        logIn: 'Iniciar sesión',
        registerSubmit: 'Crear cuenta',
        platformAdmin: 'Administración de la Plataforma',
        adminNote: 'Operaciones globales — requiere privilegios explícitos de plataforma.',
        auditLogs: 'Registros de Auditoría',
        recentAudit: 'Actividad reciente de auditoría',
        noAudit: 'Aún no hay registros de auditoría.',
        organizationsCount: 'Organizaciones',
        usersCount: 'Usuarios',
        activeSubs: 'Suscripciones activas / en prueba',

        password: 'Contraseña',
        createAccount: 'Crear una cuenta',
        alreadyRegistered: '¿Ya tienes cuenta?',
        newHere: '¿Nuevo por aquí?',
        rememberMe: 'Recuérdame',
        forgotPassword: 'Olvidé mi contraseña',
        forgotNote: 'Ingresa tu correo y te enviaremos un enlace de restablecimiento.',
        sendResetLink: 'Enviar enlace de restablecimiento',
        resetPassword: 'Restablecer contraseña',
        verifyEmail: 'Verifica tu correo',
        verifyNote: 'Enviamos un enlace de verificación a',
        resendLink: 'Reenviar enlace de verificación',

        dashboard: 'Panel',
        welcomeBack: 'Bienvenido de nuevo',
        yourProjects: 'Tus proyectos',
        manageProjects: 'Gestionar proyectos',
        noProjects: 'Aún no hay proyectos.',
        createOne: 'Crear uno',
        organizations: 'Organizaciones',
        projects: 'Proyectos',
        projectsCountOne: '{count} proyecto',
        projectsCountOther: '{count} proyectos',
        create: 'Crear',
        newProjectName: 'Nombre del nuevo proyecto',
        exampleModule: 'Módulo de ejemplo — extraíble sin afectar la base SaaS.',
        organizationsTitle: 'Organizaciones',
        organizationsNote: 'Organizaciones a las que perteneces. Los proyectos se limitan a tu organización activa.',
        newOrganizationName: 'Nombre de la nueva organización',
        noOrganizations: 'Aún no hay organizaciones.',
        switch: 'Cambiar',
        active: 'activa',
        profile: 'Perfil',
        profileNote: 'Gestiona los datos de tu cuenta y la contraseña.',
        saveProfile: 'Guardar perfil',
        changePassword: 'Cambiar contraseña',
        currentPassword: 'Contraseña actual',
        newPassword: 'Nueva contraseña',
        confirmPassword: 'Confirmar contraseña',
        updatePassword: 'Actualizar contraseña',
        name: 'Nombre',
        email: 'Correo electrónico',
        logOut: 'Salir',
        backHome: 'Inicio',
        backDashboard: 'Panel',
        language: 'Idioma',
        search: 'Buscar',
        billingUsage: 'Facturación y Uso',
        files: 'Archivos',
        workflows: 'Workflows',
        notifications: 'Notificaciones',
        apiKeys: 'Claves API',
        webhooks: 'Webhooks',
        aiPlayground: 'Playground de IA',
        guidedTourTitle: 'Explora todo el kit en 5 minutos',
        guidedTourNote: 'Cada paso usa datos reales de tu organización. Pulsa Ctrl+K en cualquier lugar para buscar.',
        tourProject: 'Crea tu primer proyecto',
        tourMember: 'Invita a un compañero',
        tourFile: 'Sube un archivo (descargas firmadas)',
        tourApiKey: 'Crea una clave API (se muestra una sola vez)',
        tourWebhook: 'Registra un endpoint de webhook',
        tourSubscription: 'Inicia una suscripción',
        confirmNewPassword: 'Confirmar nueva contraseña',
        languagePreference: 'Idioma de la interfaz',
        languageSaved: 'Idioma actualizado.',
        legalTerms: 'Términos de servicio',
        legalPrivacy: 'Política de privacidad',
        legalDocuments: 'Documentos legales',
        acceptLegalPrefix: 'He leído y acepto los',
        acceptLegalJoin: 'y la',
        legalUpdateTitle: 'Revisa nuestras novedades',
        legalUpdateNote: 'Hemos actualizado los documentos siguientes. Acéptalos para continuar donde lo dejaste.',
        acceptAndContinue: 'Aceptar y continuar',
        legalTemplateNotice:
            'Texto modelo. Quien opere esta aplicación debe revisarlo con asesoría legal antes de usarlo.',
        legalLastUpdated: 'Última actualización',
        legalDataProtectionContact: 'Contacto de protección de datos',
        legalNothingPending: 'Todos los documentos están al día.',
        legalContinue: 'Continuar',
        privacy: 'Privacidad',
        privacyNote: 'Exporta tus datos, cambia tu correo o solicita la eliminación de tu cuenta.',
        privacyExport: 'Exportar tus datos',
        privacyExportNote:
            'Recibes un archivo JSON con los datos que guardamos sobre ti: cuenta, proyectos, preferencias, aceptaciones legales, consentimientos, sesiones e historial de auditoría y, cuando están habilitados, organizaciones, archivos, notificaciones y conversaciones de IA.',
        privacyExportReady: 'Tu exportación está lista.',
        privacyExportPreparing: 'Tu exportación se está preparando. Te enviaremos un correo cuando esté lista.',
        privacyExportExpires: 'Expira',
        privacyExportRequest: 'Solicitar exportación',
        privacyExportDelete: 'Eliminar exportación',
        privacyExportDownload: 'Descargar (JSON)',
        privacyChangeEmail: 'Cambiar correo',
        privacyChangeEmailNote:
            'Enviamos un enlace de confirmación a la nueva dirección. El enlace es válido durante 60 minutos.',
        privacyNewEmail: 'Nueva dirección de correo',
        privacySendConfirmation: 'Enviar enlace de confirmación',
        privacyEmailPending: 'Enviamos un enlace de confirmación a',
        privacyEmailConfirmed: 'Tu dirección de correo ahora es',
        privacyEmailInvalidLink:
            'Este enlace de confirmación no es válido o ha caducado. Solicita uno nuevo en la página de privacidad.',
        privacyDeleteAccount: 'Eliminar cuenta',
        privacyDeleteNote:
            'Tu cuenta se elimina {grace} días después de la solicitud. Hasta entonces puedes retirarla, y la cuenta queda limitada a esta página.',
        privacyDeleteHint: 'Esto confirma la eliminación de tu cuenta.',
        privacyTypeDelete: 'Escribe DELETE',
        privacyDeleteSubmit: 'Solicitar la eliminación de la cuenta',
        privacyBlockers: 'Resuelve lo siguiente antes de solicitar la eliminación:',
        privacyDeletionPending: 'Tu cuenta se eliminará el',
        privacyDeletionOverdue:
            'El plazo ha terminado y la eliminación no se ha completado. Contacta con soporte si no termina pronto.',
        privacyDeletionWithdraw: 'Retirar solicitud',
        privacyRestrictedNote:
            'Mientras la solicitud esté pendiente, esta es la única página disponible, además de los documentos legales.',
        privacyDeletionBanner:
            'La eliminación de la cuenta está pendiente. Solo la página de privacidad está disponible hasta que retires la solicitud.',
        cookieBannerTitle: 'Cookies',
        cookieBannerText:
            'Las cookies esenciales mantienen el sitio en marcha. Con tu permiso, también usamos cookies opcionales para los fines siguientes.',
        cookieBannerAccept: 'Aceptar todo',
        cookieBannerReject: 'Solo las esenciales',
        cookieBannerSave: 'Guardar opciones',
        cookiePreferences: 'Preferencias de cookies',
        consentAnalytics: 'Analítica',
        consentAnalyticsNote: 'Mide cómo se usa el sitio.',
        consentMarketing: 'Marketing',
        consentMarketingNote: 'Apoya la publicidad y mide las campañas.',
        privacyConsents: 'Cookies opcionales',
        privacyConsentsNote:
            'Tu elección dura seis meses y cada cambio queda en tu historial de consentimientos. Puedes cambiarla aquí en cualquier momento.',
        privacyConsentGranted: 'Permitido',
        privacyConsentWithdrawn: 'No permitido',
        privacyConsentUndecided: 'Sin elección todavía',
        privacyConsentAllow: 'Permitir',
        privacyConsentWithdraw: 'Retirar',
    },
} as const;

export type MessageKey = keyof (typeof dict)['en-US'];

export function normalizeLocale(value?: string | null): Locale | null {
    if (value === 'en-US' || value === 'pt-BR' || value === 'es-ES') return value;
    return null;
}

export function t(locale: Locale, key: MessageKey): string {
    return dict[locale][key] ?? dict['en-US'][key];
}

export function detectLocale(): Locale {
    if (typeof window === 'undefined') return 'en-US';
    const saved = normalizeLocale(window.localStorage.getItem('locale'));
    if (saved) return saved;
    const lang = window.navigator.language;
    if (lang.startsWith('pt')) return 'pt-BR';
    if (lang.startsWith('es')) return 'es-ES';
    return 'en-US';
}

export function saveLocale(locale: Locale) {
    if (typeof window !== 'undefined') {
        window.localStorage.setItem('locale', locale);
    }
    if (typeof document !== 'undefined') {
        document.documentElement.lang = locale;
    }
}

export interface WelcomeCopy {
    navFeatures: string;
    navDocs: string;
    navDemo: string;
    languageLabel: string;
    eyebrowPrefix: string;
    eyebrowSuffix: string;
    heroTitle: string;
    heroLead: (available: number, total: number) => string;
    ctaDemo: string;
    ctaGitHub: string;
    benchmarkNote: string;
    skipHeading: string;
    skipItems: [string, string][];
    verifyBefore: string;
    verifyMatrix: string;
    verifyMiddle: string;
    verifyDocs: string;
    verifyAfter: string;
    verifyDemo: string;
    mitHeading: string;
    mitLead: string;
    mitCols: [string, string, string];
    mitRows: { topic: string; detail: string; note: string }[];
    compareHeading: string;
    fromScratchTitle: string;
    fromScratchItems: string[];
    withKitTitle: string;
    withKitItems: string[];
    getHeading: string;
    getLeadBefore: string;
    getLeadAfter: string;
    ctaClone: string;
    ctaQuickstart: string;
    faqHeading: string;
    faq: [string, string][];
    footer: string;
}

const WELCOME_COPY: Record<Locale, WelcomeCopy> = {
    'en-US': {
        navFeatures: 'Features',
        navDocs: 'Docs',
        navDemo: 'Live demo',
        languageLabel: 'Language',
        eyebrowPrefix: 'Built on Laravel for Rust v',
        eyebrowSuffix: ' · Independent product, not affiliated with the Laravel team',
        heroTitle: 'Ship your SaaS in Rust. Skip rebuilding the foundations.',
        heroLead: (available, total) =>
            `Build your next SaaS with Rust, without rebuilding the foundations. Auth, mandatory MFA, organizations, billing, durable workflows, admin and an AI gateway — ${available} of ${total} capabilities implemented and covered by automated tests, running in the live demo.`,
        ctaDemo: 'View live demo',
        ctaGitHub: 'View on GitHub (MIT)',
        benchmarkNote:
            'Demo account: demo@example.com · Release benchmark: p95 5.99 ms over 900 requests, 0 failures (lightweight endpoints — scope in benchmarks/).',
        skipHeading: 'What you don’t rebuild',
        skipItems: [
            [
                'Authentication & mandatory MFA',
                'Register, login, TOTP MFA, verification, password reset — already wired and tested.',
            ],
            [
                'Organizations & typed RBAC',
                'Multi-tenancy with membership-proven isolation, scoped API keys and five typed roles.',
            ],
            [
                'Billing that activates itself',
                'Stripe hosted checkout; signed atomic webhooks drive the subscription state machine.',
            ],
            ['Usage metering', 'Atomic idempotent per-tenant counters with plan limits enforced before calls.'],
            ['Durable workflows', 'Onboarding, trials, export and deletion that survive worker restarts.'],
            ['Admin, audit & API keys', 'Platform console, append-only audit trail, hashed keys shown exactly once.'],
        ],
        verifyBefore: 'Every item is verifiable: see the ',
        verifyMatrix: 'capability matrix',
        verifyMiddle: ', the ',
        verifyDocs: 'documentation',
        verifyAfter: ', or run it in the ',
        verifyDemo: 'live demo',
        mitHeading: '100% Open Source (MIT License)',
        mitLead:
            'The entire codebase ships under the OSI-approved MIT License — free for personal and commercial applications, with zero royalties, no revenue restrictions, and no paid edition gates.',
        mitCols: ['Policy', 'Terms', 'What it means'],
        mitRows: [
            {
                topic: 'License',
                detail: 'MIT License (OSI-approved)',
                note: '100% open source — use, modify, distribute, and ship commercial SaaS products freely.',
            },
            {
                topic: 'Cost & royalties',
                detail: 'US$0 forever',
                note: 'No paid editions, no revenue thresholds, no donation obligations.',
            },
            {
                topic: 'Control & ownership',
                detail: 'Full source on GitHub',
                note: 'No DRM, no license server, no phone-home. Your app never depends on our infrastructure.',
            },
        ],
        compareHeading: 'Build it yourself, or start here',
        fromScratchTitle: 'From scratch',
        fromScratchItems: [
            'Weeks of auth, tenancy and billing glue before your first feature.',
            'Webhook signature, idempotency and state bugs discovered in production.',
            'Security surface you must audit alone, tenant by tenant.',
        ],
        withKitTitle: 'With this kit',
        withKitItems: [
            '127 automated Full tests (+ 31 Minimal) covering tenancy, MFA, billing, workflows and security gates.',
            'Stripe proven end-to-end in sandbox: checkout paid, webhooks signed, plan activated.',
            'Customer modules live outside the core — upgrades stay possible.',
        ],
        getHeading: 'Get the kit',
        getLeadBefore: 'Clone the repository directly from GitHub under the MIT License or install the prebuilt ',
        getLeadAfter: ' CLI from GitHub Releases or crates.io.',
        ctaClone: 'Clone on GitHub (MIT)',
        ctaQuickstart: 'Quickstart guide',
        faqHeading: 'Questions',
        faq: [
            [
                'Is it really 100% open source?',
                'Yes — the entire codebase is licensed under the standard OSI-approved MIT License, with zero royalties or revenue restrictions.',
            ],
            [
                'What do I pay to start or scale?',
                'Nothing. Build and ship commercial SaaS products freely with zero royalties or licensing fees.',
            ],
            [
                'Can I see it working first?',
                'Yes — the live demo runs a real production SaaS built on top of this kit.',
            ],
            [
                'What if Laravel for Rust changes?',
                'The kit validates each pinned Laravel for Rust release and documents its upgrade guides; customer code stays outside the core.',
            ],
        ],
        footer: 'Laravel Rust SaaS Kit — 100% Open Source under the MIT License. Independent project, not affiliated with the Laravel team.',
    },
    'pt-BR': {
        navFeatures: 'Recursos',
        navDocs: 'Documentação',
        navDemo: 'Demo ao vivo',
        languageLabel: 'Idioma',
        eyebrowPrefix: 'Construído com Laravel for Rust v',
        eyebrowSuffix: ' · Projeto independente, sem afiliação com a equipe Laravel',
        heroTitle: 'Lance seu SaaS em Rust. Pare de reconstruir as fundações.',
        heroLead: (available, total) =>
            `Construa seu próximo SaaS em Rust sem reescrever a base. Autenticação, MFA obrigatório, organizações, cobrança, workflows duráveis, admin e gateway de IA — ${available} de ${total} capacidades implementadas e cobertas por testes automatizados, rodando na demo ao vivo.`,
        ctaDemo: 'Ver a demo ao vivo',
        ctaGitHub: 'Ver no GitHub (MIT)',
        benchmarkNote:
            'Conta demo: demo@example.com · Benchmark release: p95 de 5,99 ms em 900 requisições, 0 falhas (endpoints leves — detalhes em benchmarks/).',
        skipHeading: 'O que você não precisa reconstruir',
        skipItems: [
            [
                'Autenticação e MFA obrigatório',
                'Cadastro, login, TOTP MFA, verificação de e-mail e redefinição de senha prontos e testados.',
            ],
            [
                'Organizações e RBAC tipado',
                'Multi-tenancy com isolamento comprovado por membership, API keys escopadas e cinco papéis tipados.',
            ],
            [
                'Cobrança que se ativa sozinha',
                'Checkout hospedado do Stripe; webhooks assinados e atômicos controlam a máquina de estados da assinatura.',
            ],
            [
                'Medição de uso (metering)',
                'Contadores atômicos e idempotentes por tenant com limites de plano aplicados antes das chamadas.',
            ],
            [
                'Workflows duráveis',
                'Onboarding, trials, exportação e exclusão de organizações que sobrevivem a reinícios de workers.',
            ],
            [
                'Admin, auditoria e chaves de API',
                'Console de plataforma, trilha de auditoria append-only e chaves em hash exibidas uma única vez.',
            ],
        ],
        verifyBefore: 'Cada item é verificável: consulte a ',
        verifyMatrix: 'matriz de capacidades',
        verifyMiddle: ', a ',
        verifyDocs: 'documentação',
        verifyAfter: ', ou teste na ',
        verifyDemo: 'demo ao vivo',
        mitHeading: '100% Open Source (Licença MIT)',
        mitLead:
            'Todo o código-fonte é distribuído sob a Licença MIT (aprovada pela OSI) — gratuito para uso pessoal e comercial, sem royalties, sem restrições de receita e sem recursos trancados em edição paga.',
        mitCols: ['Política', 'Termos', 'O que significa'],
        mitRows: [
            {
                topic: 'Licença',
                detail: 'Licença MIT (aprovada pela OSI)',
                note: '100% open source — use, modifique, distribua e publique produtos SaaS comerciais livremente.',
            },
            {
                topic: 'Custos e royalties',
                detail: 'US$ 0 para sempre',
                note: 'Sem edições pagas, sem teto de faturamento e sem obrigação de doação.',
            },
            {
                topic: 'Controle e propriedade',
                detail: 'Código completo no GitHub',
                note: 'Sem DRM, sem servidor de licença e sem telemetria externa. Seu app nunca depende da nossa infraestrutura.',
            },
        ],
        compareHeading: 'Construa do zero ou comece daqui',
        fromScratchTitle: 'Do zero',
        fromScratchItems: [
            'Semanas integrando autenticação, multi-tenancy e billing antes da primeira funcionalidade.',
            'Bugs de assinatura de webhook, idempotência e estado descobertos em produção.',
            'Superfície de segurança que você precisa auditar sozinho, tenant por tenant.',
        ],
        withKitTitle: 'Com este kit',
        withKitItems: [
            '127 testes automatizados no perfil Full (+ 31 no Minimal) cobrindo tenancy, MFA, billing, workflows e gates de segurança.',
            'Stripe validado ponta a ponta em sandbox: checkout pago, webhooks assinados e plano ativado.',
            'Módulos do cliente ficam fora do núcleo — atualizações continuam simples.',
        ],
        getHeading: 'Baixe o kit',
        getLeadBefore: 'Clone o repositório diretamente do GitHub sob a Licença MIT ou instale a CLI pré-compilada ',
        getLeadAfter: ' pelo GitHub Releases ou crates.io.',
        ctaClone: 'Clonar no GitHub (MIT)',
        ctaQuickstart: 'Guia rápido',
        faqHeading: 'Perguntas frequentes',
        faq: [
            [
                'É realmente 100% open source?',
                'Sim — toda a base de código usa a Licença MIT padrão aprovada pela OSI, sem royalties nem restrições de receita.',
            ],
            [
                'Quanto eu pago para começar ou escalar?',
                'Nada. Construa e comercialize seu SaaS livremente com zero royalties e zero taxas de licença.',
            ],
            [
                'Posso ver funcionando antes?',
                'Sim — a demo ao vivo executa um SaaS real em produção construído sobre este kit.',
            ],
            [
                'E se o Laravel for Rust mudar?',
                'O kit valida cada versão fixada do Laravel for Rust e documenta guias de atualização; o código do cliente permanece isolado fora do núcleo.',
            ],
        ],
        footer: 'Laravel Rust SaaS Kit — 100% Open Source sob a Licença MIT. Projeto independente, sem afiliação com a equipe Laravel.',
    },
    'es-ES': {
        navFeatures: 'Funciones',
        navDocs: 'Documentación',
        navDemo: 'Demo en vivo',
        languageLabel: 'Idioma',
        eyebrowPrefix: 'Construido con Laravel for Rust v',
        eyebrowSuffix: ' · Proyecto independiente, sin afiliación con el equipo de Laravel',
        heroTitle: 'Lanza tu SaaS en Rust. Deja de reconstruir los cimientos.',
        heroLead: (available, total) =>
            `Construye tu próximo SaaS en Rust sin rehacer la base. Autenticación, MFA obligatorio, organizaciones, facturación, workflows duraderos, admin y gateway de IA — ${available} de ${total} capacidades implementadas y cubiertas por pruebas automatizadas, ejecutándose en la demo en vivo.`,
        ctaDemo: 'Ver la demo en vivo',
        ctaGitHub: 'Ver en GitHub (MIT)',
        benchmarkNote:
            'Cuenta demo: demo@example.com · Benchmark release: p95 5,99 ms en 900 solicitudes, 0 fallos (endpoints ligeros — detalles en benchmarks/).',
        skipHeading: 'Lo que no tienes que reconstruir',
        skipItems: [
            [
                'Autenticación y MFA obligatorio',
                'Registro, inicio de sesión, TOTP MFA, verificación y restablecimiento listos y probados.',
            ],
            [
                'Organizaciones y RBAC tipado',
                'Multi-tenancy con aislamiento verificado por membresía, claves API acotadas y cinco roles tipados.',
            ],
            [
                'Facturación que se activa sola',
                'Checkout hospedado de Stripe; webhooks firmados y atómicos controlan la máquina de estados.',
            ],
            [
                'Medición de uso (metering)',
                'Contadores atómicos e idempotentes por tenant con límites de plan aplicados antes de las llamadas.',
            ],
            [
                'Workflows duraderos',
                'Onboarding, pruebas, exportación y eliminación que sobreviven a reinicios de workers.',
            ],
            [
                'Admin, auditoría y claves API',
                'Consola de plataforma, registro de auditoría append-only y claves en hash mostradas una sola vez.',
            ],
        ],
        verifyBefore: 'Cada elemento es verificable: consulta la ',
        verifyMatrix: 'matriz de capacidades',
        verifyMiddle: ', la ',
        verifyDocs: 'documentación',
        verifyAfter: ', o pruébalo en la ',
        verifyDemo: 'demo en vivo',
        mitHeading: '100% Open Source (Licencia MIT)',
        mitLead:
            'Todo el código fuente se distribuye bajo la Licencia MIT (aprobada por la OSI) — gratuito para uso personal y comercial, sin regalías, sin restricciones de ingresos y sin funciones bloqueadas.',
        mitCols: ['Política', 'Términos', 'Qué significa'],
        mitRows: [
            {
                topic: 'Licencia',
                detail: 'Licencia MIT (aprobada por la OSI)',
                note: '100% open source — usa, modifica, distribuye y lanza productos SaaS comerciales libremente.',
            },
            {
                topic: 'Coste y regalías',
                detail: 'US$0 para siempre',
                note: 'Sin ediciones de pago, sin límites de ingresos y sin obligaciones de donación.',
            },
            {
                topic: 'Control y propiedad',
                detail: 'Código completo en GitHub',
                note: 'Sin DRM, sin servidor de licencias y sin telemetría externa. Tu app nunca depende de nuestra infraestructura.',
            },
        ],
        compareHeading: 'Constrúyelo desde cero o empieza aquí',
        fromScratchTitle: 'Desde cero',
        fromScratchItems: [
            'Semanas integrando autenticación, multi-tenancy y facturación antes de tu primera función.',
            'Errores de firma de webhook, idempotencia y estado descubiertos en producción.',
            'Superficie de seguridad que debes auditar solo, tenant por tenant.',
        ],
        withKitTitle: 'Con este kit',
        withKitItems: [
            '127 pruebas automatizadas en el perfil Full (+ 31 en Minimal) cubriendo tenancy, MFA, facturación, workflows y seguridad.',
            'Stripe probado de principio a fin en sandbox: checkout pagado, webhooks firmados y plan activado.',
            'Los módulos del cliente viven fuera del núcleo — las actualizaciones siguen siendo posibles.',
        ],
        getHeading: 'Obtén el kit',
        getLeadBefore:
            'Clona el repositorio directamente desde GitHub bajo la Licencia MIT o instala la CLI precompilada ',
        getLeadAfter: ' desde GitHub Releases o crates.io.',
        ctaClone: 'Clonar en GitHub (MIT)',
        ctaQuickstart: 'Guía rápida',
        faqHeading: 'Preguntas frecuentes',
        faq: [
            [
                '¿Es realmente 100% open source?',
                'Sí — toda la base de código usa la Licencia MIT estándar aprobada por la OSI, sin regalías ni restricciones de ingresos.',
            ],
            [
                '¿Cuánto pago para empezar o escalar?',
                'Nada. Construye y lanza productos SaaS comerciales libremente con cero regalías ni tarifas de licencia.',
            ],
            [
                '¿Puedo verlo funcionando primero?',
                'Sí — la demo en vivo ejecuta un SaaS real en producción construido sobre este kit.',
            ],
            [
                '¿Qué pasa si cambia Laravel for Rust?',
                'El kit valida cada versión fijada de Laravel for Rust y documenta guías de actualización; el código del cliente se mantiene fuera del núcleo.',
            ],
        ],
        footer: 'Laravel Rust SaaS Kit — 100% Open Source bajo la Licencia MIT. Proyecto independiente, sin afiliación con el equipo de Laravel.',
    },
};

export function welcomeCopy(locale: Locale): WelcomeCopy {
    return WELCOME_COPY[locale] ?? WELCOME_COPY['en-US'];
}

export function formatMoney(locale: Locale, minorUnits: number, currency: string): string {
    return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(minorUnits / 100);
}

export function formatDate(locale: Locale, iso: string, timeZone = 'UTC'): string {
    return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone }).format(new Date(iso));
}

export function plural(locale: Locale, count: number, forms: { one: string; other: string }): string {
    const rule = new Intl.PluralRules(locale).select(count);
    const template = rule === 'one' ? forms.one : forms.other;
    return template.replace('{count}', String(count));
}
