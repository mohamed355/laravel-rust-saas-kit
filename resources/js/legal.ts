import type { Locale } from './i18n';

export type LegalDocumentKey = 'terms' | 'privacy';

export interface LegalSection {
    heading: string;
    paragraphs: string[];
}

export interface LegalText {
    title: string;
    sections: LegalSection[];
}

type LegalLocale = 'en-US' | 'pt-BR';

/**
 * Template legal texts (SPEC-031). They are not legal advice: the operator must have them
 * reviewed before use. When a text changes, bump the matching `LegalDocument::version` in
 * `src/models/legal_acceptance.rs` so every user accepts the new version.
 */
const LEGAL: Record<LegalLocale, Record<LegalDocumentKey, LegalText>> = {
    'en-US': {
        terms: {
            title: 'Terms of Service',
            sections: [
                {
                    heading: '1. Acceptance',
                    paragraphs: [
                        'These Terms govern your use of this application. By creating an account you agree to them and to the Privacy Policy. If you do not agree, do not create an account.',
                    ],
                },
                {
                    heading: '2. Your account',
                    paragraphs: [
                        'You must provide accurate information, keep your credentials secret and enable the multi-factor authentication the application requires. You are responsible for activity carried out from your account.',
                        'You can correct your name and e-mail address and close your account from the privacy page.',
                    ],
                },
                {
                    heading: '3. Acceptable use',
                    paragraphs: [
                        'You may not use the application to break the law, to harm others, to attack the service or other users, or to store unlawful content. The operator may suspend accounts that put the service or other users at risk.',
                    ],
                },
                {
                    heading: '4. Paid plans and billing',
                    paragraphs: [
                        'Paid plans are charged by the payment provider you choose. The application never stores your card data. Prices, limits and renewal rules are shown on the pricing page before you subscribe.',
                        'You can cancel a subscription at any time. Access to paid features ends at the end of the period already paid.',
                    ],
                },
                {
                    heading: '5. Your content',
                    paragraphs: [
                        'You keep ownership of the content you store in the application. You grant the operator a limited license to host and process it only to run the service for you.',
                    ],
                },
                {
                    heading: '6. Organizations',
                    paragraphs: [
                        'When you join an organization, the people who manage it may see your name, e-mail address and the work you do inside it, and may remove you. Deleting your account does not delete the organizations you belong to.',
                    ],
                },
                {
                    heading: '7. Closing accounts',
                    paragraphs: [
                        'You can request the deletion of your account at any time. The account is restricted right away and erased after the grace period shown on the privacy page, unless you cancel the request.',
                    ],
                },
                {
                    heading: '8. Availability',
                    paragraphs: [
                        'The application is provided "as is". To the extent the law allows, the operator is not liable for indirect losses or for data you did not keep a copy of. Export your data regularly.',
                    ],
                },
                {
                    heading: '9. Changes',
                    paragraphs: [
                        'The operator may update these Terms. The new version is published here with a new date and you are asked to accept it the next time you sign in.',
                    ],
                },
                {
                    heading: '10. Contact',
                    paragraphs: ['Questions about these Terms go to the contact published on the Privacy Policy.'],
                },
            ],
        },
        privacy: {
            title: 'Privacy Policy',
            sections: [
                {
                    heading: '1. Who is responsible',
                    paragraphs: [
                        'The operator of this application is the controller (controlador) of the personal data described here. The data protection contact below receives requests about your data.',
                    ],
                },
                {
                    heading: '2. Data we process',
                    paragraphs: [
                        'Account data: name, e-mail address and password (stored only as a hash).',
                        'Session data: IP address and browser user agent, kept while the session is active.',
                        'Content you create: projects, files and messages, including inside organizations you join.',
                        'Billing: the identifier of your customer record at the payment provider. Card data stays with the provider.',
                    ],
                },
                {
                    heading: '3. Why we process it',
                    paragraphs: [
                        'To create and run your account and fulfill the contract with you (LGPD art. 7º, V; GDPR art. 6(1)(b)).',
                        'To keep the service secure and keep an audit trail (legitimate interest).',
                        'For anything optional, such as non-essential cookies, only with your consent, which you can withdraw at any time.',
                    ],
                },
                {
                    heading: '4. Cookies',
                    paragraphs: [
                        'The application uses essential cookies to keep you signed in and to protect forms. Non-essential cookies are set only after you accept them.',
                    ],
                },
                {
                    heading: '5. Who we share with',
                    paragraphs: [
                        "Service providers that help run the application, such as hosting, e-mail delivery and payment providers, acting on the operator's instructions. Personal data is not sold.",
                    ],
                },
                {
                    heading: '6. How long we keep it',
                    paragraphs: [
                        'Account data is kept while the account is active. Security audit entries are kept for 365 days. Data exports expire after a few days. A deleted account is erased at the end of the grace period.',
                    ],
                },
                {
                    heading: '7. Your rights',
                    paragraphs: [
                        'You can access and export your data, correct it, request its deletion and withdraw consent from the privacy page. You also have the right to information about sharing and to complain to the data protection authority.',
                    ],
                },
                {
                    heading: '8. Security',
                    paragraphs: [
                        'Passwords are hashed, secrets are encrypted and multi-factor authentication is required. No measure is perfect: report anything suspicious to the contact below.',
                    ],
                },
                {
                    heading: '9. International transfers',
                    paragraphs: [
                        'Service providers may process data in other countries. When that happens, the operator uses the safeguards the law requires.',
                    ],
                },
                {
                    heading: '10. Children and teenagers',
                    paragraphs: [
                        'The application is not directed to children or teenagers and must not be used by them without the authorization the law requires.',
                    ],
                },
                {
                    heading: '11. Changes',
                    paragraphs: [
                        'When this Policy changes, the new version is published here with a new date and you are asked to accept it the next time you sign in.',
                    ],
                },
            ],
        },
    },
    'pt-BR': {
        terms: {
            title: 'Termos de Serviço',
            sections: [
                {
                    heading: '1. Aceitação',
                    paragraphs: [
                        'Estes Termos regem o uso deste aplicativo. Ao criar uma conta, você concorda com eles e com a Política de Privacidade. Se não concordar, não crie uma conta.',
                    ],
                },
                {
                    heading: '2. Sua conta',
                    paragraphs: [
                        'Você deve informar dados corretos, manter suas credenciais em sigilo e ativar a autenticação de dois fatores exigida pelo aplicativo. Você responde pela atividade realizada na sua conta.',
                        'Você pode corrigir seu nome e seu e-mail e encerrar sua conta pela página de privacidade.',
                    ],
                },
                {
                    heading: '3. Uso aceitável',
                    paragraphs: [
                        'Não é permitido usar o aplicativo para violar a lei, prejudicar terceiros, atacar o serviço ou outros usuários, nem para armazenar conteúdo ilegal. O operador pode suspender contas que coloquem o serviço ou outros usuários em risco.',
                    ],
                },
                {
                    heading: '4. Planos pagos e cobrança',
                    paragraphs: [
                        'Os planos pagos são cobrados pelo provedor de pagamento que você escolher. O aplicativo nunca armazena os dados do seu cartão. Preços, limites e regras de renovação são mostrados na página de preços antes da assinatura.',
                        'Você pode cancelar a assinatura a qualquer momento. O acesso aos recursos pagos termina ao fim do período já pago.',
                    ],
                },
                {
                    heading: '5. Seu conteúdo',
                    paragraphs: [
                        'Você continua sendo dono do conteúdo que guarda no aplicativo. Você concede ao operador uma licença limitada para hospedar e tratar esse conteúdo somente para prestar o serviço a você.',
                    ],
                },
                {
                    heading: '6. Organizações',
                    paragraphs: [
                        'Ao entrar em uma organização, quem a administra pode ver seu nome, seu e-mail e o trabalho que você faz nela, e pode remover você. Excluir sua conta não exclui as organizações das quais você participa.',
                    ],
                },
                {
                    heading: '7. Encerramento de contas',
                    paragraphs: [
                        'Você pode pedir a exclusão da sua conta a qualquer momento. A conta é bloqueada imediatamente e apagada após o prazo de carência mostrado na página de privacidade, a menos que você cancele o pedido.',
                    ],
                },
                {
                    heading: '8. Disponibilidade',
                    paragraphs: [
                        'O aplicativo é fornecido "no estado em que se encontra". Na medida permitida pela lei, o operador não responde por perdas indiretas nem por dados dos quais você não guardou cópia. Exporte seus dados com regularidade.',
                    ],
                },
                {
                    heading: '9. Alterações',
                    paragraphs: [
                        'O operador pode atualizar estes Termos. A nova versão é publicada aqui com nova data e você será solicitado a aceitá-la no próximo acesso.',
                    ],
                },
                {
                    heading: '10. Contato',
                    paragraphs: [
                        'Dúvidas sobre estes Termos devem ser enviadas ao contato publicado na Política de Privacidade.',
                    ],
                },
            ],
        },
        privacy: {
            title: 'Política de Privacidade',
            sections: [
                {
                    heading: '1. Quem é o responsável',
                    paragraphs: [
                        'O operador deste aplicativo é o controlador dos dados pessoais descritos aqui. O contato de proteção de dados indicado abaixo recebe pedidos sobre os seus dados.',
                    ],
                },
                {
                    heading: '2. Dados que tratamos',
                    paragraphs: [
                        'Dados da conta: nome, e-mail e senha (armazenada apenas em forma de hash).',
                        'Dados de sessão: endereço IP e identificação do navegador, mantidos enquanto a sessão estiver ativa.',
                        'Conteúdo que você cria: projetos, arquivos e mensagens, inclusive dentro das organizações das quais você participa.',
                        'Cobrança: o identificador do seu cadastro no provedor de pagamento. Os dados do cartão ficam com o provedor.',
                    ],
                },
                {
                    heading: '3. Por que tratamos',
                    paragraphs: [
                        'Para criar e manter sua conta e cumprir o contrato com você (LGPD, art. 7º, V; GDPR, art. 6(1)(b)).',
                        'Para manter o serviço seguro e registrar a trilha de auditoria (interesse legítimo).',
                        'Para tudo que é opcional, como cookies não essenciais, somente com o seu consentimento, que você pode revogar a qualquer momento.',
                    ],
                },
                {
                    heading: '4. Cookies',
                    paragraphs: [
                        'O aplicativo usa cookies essenciais para manter você conectado e proteger os formulários. Cookies não essenciais só são definidos depois do seu aceite.',
                    ],
                },
                {
                    heading: '5. Com quem compartilhamos',
                    paragraphs: [
                        'Provedores de serviço que ajudam a operar o aplicativo, como hospedagem, envio de e-mails e pagamento, tratando dados por conta e ordem do operador. Dados pessoais não são vendidos.',
                    ],
                },
                {
                    heading: '6. Por quanto tempo mantemos',
                    paragraphs: [
                        'Os dados da conta são mantidos enquanto a conta estiver ativa. Registros de auditoria de segurança são mantidos por 365 dias. Exportações de dados expiram após alguns dias. Uma conta excluída é apagada ao fim do prazo de carência.',
                    ],
                },
                {
                    heading: '7. Seus direitos',
                    paragraphs: [
                        'Você pode acessar e exportar seus dados, corrigi-los, pedir sua exclusão e revogar consentimentos pela página de privacidade. Você também tem direito a informações sobre compartilhamento e a reclamar à autoridade de proteção de dados.',
                    ],
                },
                {
                    heading: '8. Segurança',
                    paragraphs: [
                        'Senhas são armazenadas em forma de hash, segredos são criptografados e a autenticação de dois fatores é obrigatória. Nenhuma medida é perfeita: relate qualquer situação suspeita ao contato abaixo.',
                    ],
                },
                {
                    heading: '9. Transferências internacionais',
                    paragraphs: [
                        'Provedores de serviço podem tratar dados em outros países. Quando isso acontece, o operador utiliza as salvaguardas exigidas pela lei.',
                    ],
                },
                {
                    heading: '10. Crianças e adolescentes',
                    paragraphs: [
                        'O aplicativo não é direcionado a crianças ou adolescentes e não deve ser usado por eles sem a autorização que a lei exige.',
                    ],
                },
                {
                    heading: '11. Alterações',
                    paragraphs: [
                        'Quando esta Política mudar, a nova versão será publicada aqui com nova data e você será solicitado a aceitá-la no próximo acesso.',
                    ],
                },
            ],
        },
    },
};

export function legalText(locale: Locale, document: LegalDocumentKey): LegalText {
    const legalLocale: LegalLocale = locale === 'pt-BR' ? 'pt-BR' : 'en-US';

    return LEGAL[legalLocale][document];
}
