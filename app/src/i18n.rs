//! pt-BR UI strings (D12 — user-facing text in pt-BR only).
//!
//! The UI references these as it is wired up (T1-3); until then, not every
//! constant has a call site, so dead-code is allowed at module level.
#![allow(dead_code)]

pub const APP_TITLE: &str = "Das Auto";
pub const SUBTITLE: &str = "Seu carro, na palma da mão";

// Tabs
pub const TAB_HOME: &str = "Início";
pub const TAB_EXPENSES: &str = "Despesas";
pub const TAB_DOCUMENTS: &str = "Documentos";
pub const TAB_ALERTS: &str = "Alertas";
pub const TAB_PARTS: &str = "Peças";
pub const TAB_PROFILE: &str = "Perfil";

// Auth
pub const AUTH_SIGNIN_TITLE: &str = "Entrar";
pub const AUTH_SIGNUP_TITLE: &str = "Criar conta";
pub const AUTH_EMAIL: &str = "E-mail";
pub const AUTH_PASSWORD: &str = "Senha";
pub const AUTH_GOOGLE: &str = "Continuar com Google";
pub const AUTH_GOOGLE_LOADING: &str = "Abrindo Google...";
pub const AUTH_OR: &str = "ou";
pub const AUTH_LOADING: &str = "Carregando...";
pub const AUTH_SWITCH_TO_SIGNUP: &str = "Não tem conta? Criar";
pub const AUTH_SWITCH_TO_SIGNIN: &str = "Já tem conta? Entrar";
pub const AUTH_FORGOT_PASSWORD: &str = "Esqueceu a senha?";

// Wizard
pub const WIZARD_TITLE_1: &str = "Novo veículo — 1 de 2";
pub const WIZARD_TITLE_2: &str = "Novo veículo — 2 de 2";
pub const WIZARD_MAKE: &str = "Marca";
pub const WIZARD_MODEL: &str = "Modelo";
pub const WIZARD_VERSION: &str = "Versão (opcional)";
pub const WIZARD_YEAR: &str = "Ano";
pub const WIZARD_FUEL: &str = "Combustível";
pub const WIZARD_PLATE: &str = "Placa";
pub const WIZARD_UF: &str = "UF";
pub const WIZARD_RENAVAM: &str = "Renavam";
pub const WIZARD_RENAVAM_HINT: &str = "11 dígitos (opcional)";
pub const WIZARD_NEXT: &str = "Avançar";
pub const WIZARD_BACK: &str = "Voltar";
pub const WIZARD_SAVE: &str = "Adicionar veículo";
pub const WIZARD_SAVING: &str = "Salvando...";
pub const WIZARD_FUEL_EMPTY: &str = "Selecione";

// Fuel labels (value = the entity's serde lowercase name)
pub const FUEL_GASOLINE: &str = "Gasolina";
pub const FUEL_ETHANOL: &str = "Álcool (etanol)";
pub const FUEL_FLEX: &str = "Flex";
pub const FUEL_DIESEL: &str = "Diesel";
pub const FUEL_HYBRID: &str = "Híbrido";
pub const FUEL_ELECTRIC: &str = "Elétrico";

/// (UF sigla, nome) — all 27.
pub const UFS: [(&str, &str); 27] = [
    ("AC", "Acre"),
    ("AL", "Alagoas"),
    ("AM", "Amazonas"),
    ("AP", "Amapá"),
    ("BA", "Bahia"),
    ("CE", "Ceará"),
    ("DF", "Distrito Federal"),
    ("ES", "Espírito Santo"),
    ("GO", "Goiás"),
    ("MA", "Maranhão"),
    ("MT", "Mato Grosso"),
    ("MS", "Mato Grosso do Sul"),
    ("MG", "Minas Gerais"),
    ("PA", "Pará"),
    ("PB", "Paraíba"),
    ("PR", "Paraná"),
    ("PE", "Pernambuco"),
    ("PI", "Piauí"),
    ("RJ", "Rio de Janeiro"),
    ("RN", "Rio Grande do Norte"),
    ("RS", "Rio Grande do Sul"),
    ("RO", "Rondônia"),
    ("RR", "Roraima"),
    ("SC", "Santa Catarina"),
    ("SP", "São Paulo"),
    ("SE", "Sergipe"),
    ("TO", "Tocantins"),
];

// Parts (T2-4)
pub const PARTS_SEARCH_PLACEHOLDER: &str = "Qual peça você procura?";
pub const PARTS_SEARCH_BUTTON: &str = "Buscar";
pub const PARTS_RESULTS: &str = "Resultados";
pub const PARTS_NO_RESULTS: &str = "Nenhum resultado para a busca.";
pub const PARTS_PRICE: &str = "Preço";
pub const PARTS_SHIPPING: &str = "Frete";
pub const PARTS_SELLER: &str = "Vendedor";
pub const PARTS_VER_ML: &str = "Ver no Mercado Livre";
pub const PARTS_ERR_UNCONFIGURED: &str = "Busca de peças não configurada.";
pub const PARTS_ERR_SERVER: &str = "Erro ao buscar peças. Tente novamente.";

// Home
pub const HOME_EMPTY_TITLE: &str = "Adicione seu primeiro veículo";
pub const HOME_EMPTY_TEXT: &str =
    "Para começar, cadastre a marca, o modelo e a placa do seu carro.";
pub const HOME_ADD: &str = "Adicionar veículo";
pub const HOME_VEHICLES: &str = "Seus veículos";
pub const HOME_SYNCING: &str = "Sincronizando...";
pub const HOME_SYNCED: &str = "Sincronizado";
pub const HOME_PENDING: &str = "{} pendentes";
pub const HOME_TAB_EMPTY: &str = "Em construção — fase 1/2.";
pub const HOME_LOGOUT: &str = "Sair";
pub const HOME_NEXT_DEADLINE: &str = "Próximo prazo";
pub const HOME_NO_PENDING: &str = "Sem pendências";
pub const HOME_SPENDING: &str = "Gastos no mês";
pub const HOME_REMOVE: &str = "Remover";
pub const HOME_REMOVE_CANCEL: &str = "Cancelar";
pub const HOME_REMOVE_Q: &str = "Remover veículo?";

// Expenses (T2-1)
pub const EXP_SELECT_VEHICLE: &str = "Veículo";
pub const EXP_MONTH: &str = "este mês";
pub const EXP_DELTA_UP: &str = "↑ {}% vs. mês anterior";
pub const EXP_DELTA_DOWN: &str = "↓ {}% vs. mês anterior";
pub const EXP_DELTA_SAME: &str = "igual ao mês anterior";
pub const EXP_DELTA_NONE: &str = "sem despesas no mês anterior";
pub const EXP_NEW: &str = "Nova despesa";
pub const EXP_CATEGORY: &str = "Categoria";
pub const EXP_TITLE_FIELD: &str = "Descrição";
pub const EXP_AMOUNT: &str = "Valor (R$)";
pub const EXP_DATE: &str = "Data";
pub const EXP_ODOMETER: &str = "Odômetro (km, opcional)";
pub const EXP_LOCATION: &str = "Local (opcional)";
pub const EXP_CANCEL: &str = "Cancelar";
pub const EXP_SAVE: &str = "Salvar despesa";
pub const EXP_SAVING: &str = "Salvando...";
pub const EXP_CAT_FUEL: &str = "Combustível";
pub const EXP_CAT_MAINT: &str = "Manutenção";
pub const EXP_CAT_TAX: &str = "Imposto";
pub const EXP_CAT_INSURANCE: &str = "Seguro";
pub const EXP_CAT_TIRE: &str = "Pneu";
pub const EXP_CAT_FINE: &str = "Multa";
pub const EXP_CAT_OTHER: &str = "Outro";
pub const EXP_EMPTY_LIST: &str = "Nenhuma despesa registrada para este veículo.";
pub const EXP_REMOVE: &str = "Remover";
pub const EXP_REMOVE_Q: &str = "Remover despesa?";
pub const EXP_ERR_TITLE: &str = "Informe uma descrição.";
pub const EXP_ERR_AMOUNT: &str = "Informe um valor maior que zero.";
pub const EXP_ERR_DATE: &str = "Data inválida.";
pub const EXP_ERR_ODOMETER: &str = "Odômetro deve ser de 0 a 3.000.000 km.";
pub const EXP_ERR_DATE_FUTURE: &str = "A data não pode ser no futuro (além de amanhã).";
pub const EXP_ERR_SAVE: &str = "Não foi possível salvar. Tente novamente.";
pub const EXP_NOTES_FIELD: &str = "Observações (opcional)";
pub const EXP_FILTER_ALL: &str = "Todas";
pub const EXP_EDIT_SAVE: &str = "Salvar alteração";
pub const EXP_EDIT: &str = "Editar despesa";
pub const EXP_DELETE: &str = "Excluir";
pub const PARTS_SAVE: &str = "Salvar comparação";
pub const PARTS_SAVE_DONE: &str = "Comparação salva.";
pub const PARTS_SAVE_NOTHING: &str = "Sem resultados para salvar.";
pub const PARTS_SAVE_NO_VEHICLE: &str = "Cadastre um veículo primeiro.";
pub const PARTS_AUGMENTED: &str = "Incluir veículo";
pub const PARTS_SORT_RELEVANCE: &str = "Relevância";
pub const PARTS_SORT_PRICE_ASC: &str = "Menor preço";
pub const PARTS_SORT_PRICE_DESC: &str = "Maior preço";
pub const PARTS_SAVED: &str = "Comparações salvas";
pub const PARTS_SAVED_COUNT: &str = "{} resultados";
pub const PARTS_NO_SAVED: &str = "Nenhuma comparação salva ainda.";

/// Month names (pt-BR), 1-indexed access by `YearMonth.month()`.
pub const MONTH_NAMES: [&str; 12] = [
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];

/// "Novembro de 2026" — month name + year (T2-1 summaries).
pub fn month_label(year: i32, month: u32) -> String {
    format!(
        "{} de {}",
        MONTH_NAMES[(month as usize).wrapping_sub(1)],
        year
    )
}

/// Formats an amount in cents as a pt-BR string: `1234567` -> "R$ 1.234,57".
pub fn money_str(cents: i64) -> String {
    let neg = cents < 0;
    let c = cents.unsigned_abs();
    let int = c / 100;
    let frac = c % 100;
    let chars: Vec<char> = int.to_string().chars().collect();
    let mut out = String::new();
    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(*ch);
    }
    format!("{}R$ {out},{:02}", if neg { "-" } else { "" }, frac)
}

// Errors / info
// O código lê SUPABASE_URL + SUPABASE_PUBLISHABLE_KEY via option_env!
// (appstate.rs): os valores são embutidos EM TEMPO DE COMPILAÇÃO. "e reconstrua"
// é o passo que a maioria esquece — sourcear o .env sem rebuild não muda nada.
pub const ERR_UNCONFIGURED: &str =
    "Supabase não configurado. Defina SUPABASE_URL e SUPABASE_PUBLISHABLE_KEY no .env e reconstrua.";
pub const ERR_OFFLINE: &str = "Sem conexão. Tente novamente.";
pub const ERR_BAD_CREDS: &str = "E-mail ou senha incorretos.";
pub const ERR_EMAIL_EXISTS: &str = "Este e-mail já está cadastrado.";
pub const ERR_RATE: &str = "Muitas tentativas. Aguarde e tente novamente.";
pub const ERR_SESSION: &str = "Sessão expirada. Entre novamente.";
pub const ERR_SERVER: &str = "Erro no servidor:";
pub const ERR_CONFLICT: &str = "Conflito com a versão salva.";
pub const ERR_NOT_FOUND: &str = "Registro não encontrado.";
pub const ERR_FILL_FIELDS: &str = "Preencha os campos obrigatórios.";
pub const ERR_YEAR: &str = "Ano inválido.";
pub const ERR_RENAVAM: &str = "Renavam deve ter 11 dígitos.";

pub const INFO_CONFIRM: &str = "Conta criada! Verifique seu e-mail para confirmar.";

// Documents (T2-2)
pub const DOC_SELECT_VEHICLE: &str = "Selecione um veículo para ver os documentos.";
pub const DOC_EMPTY_LIST: &str = "Nenhum documento cadastrado para este veículo.";
pub const DOC_UPLOAD: &str = "Anexar arquivo";
pub const DOC_NEW: &str = "Novo documento";
pub const DOC_NAME_FIELD: &str = "Nome do documento";
pub const DOC_TYPE_EMPTY: &str = "Selecione o tipo";
pub const DOC_TYPE_CRLV: &str = "CRLV";
pub const DOC_TYPE_INSURANCE: &str = "Seguro";
pub const DOC_TYPE_REGISTRATION: &str = "Licenciamento";
pub const DOC_TYPE_WARRANTY: &str = "Garantia";
pub const DOC_TYPE_OTHER: &str = "Outro";
pub const DOC_VALID_FROM: &str = "Válido desde (AAAA-MM-DD)";
pub const DOC_VALID_UNTIL: &str = "Válido até (AAAA-MM-DD)";
pub const DOC_SAVE: &str = "Salvar documento";
pub const DOC_SAVING: &str = "Salvando...";
pub const DOC_DELETE: &str = "Excluir";
pub const DOC_STATUS_EXPIRED: &str = "Vencido";
pub const DOC_STATUS_EXPIRING: &str = "Expira em breve";
pub const DOC_STATUS_VALID: &str = "Válido";

// Alerts / Deadlines (T2-2)
pub const ALT_SELECT_VEHICLE: &str = "Selecione um veículo para ver os prazos.";
pub const ALT_EMPTY_LIST: &str = "Nenhum prazo cadastrado para este veículo.";
pub const ALT_ADD: &str = "Adicionar prazo";
pub const ALT_ACTIVE_ALERTS: &str = "Alertas ativos";
pub const ALT_ALL_DEADLINES: &str = "Todos os prazos";
pub const ALT_NEW: &str = "Novo prazo";
pub const ALT_LABEL_FIELD: &str = "Descrição (ex: IPVA 2026)";
pub const ALT_KIND_EMPTY: &str = "Selecione o tipo";
pub const ALT_KIND_IPVA: &str = "IPVA";
pub const ALT_KIND_LICENSING: &str = "Licenciamento";
pub const ALT_KIND_INSURANCE: &str = "Seguro";
pub const ALT_KIND_INSPECTION: &str = "Inspeção";
pub const ALT_KIND_OTHER: &str = "Outro";
pub const ALT_DUE_DATE: &str = "Data de vencimento (AAAA-MM-DD)";
pub const ALT_DEEP_LINK_FIELD: &str = "Link do Detran (opcional)";
pub const ALT_SAVE: &str = "Salvar prazo";
pub const ALT_SAVING: &str = "Salvando...";
pub const ALT_SEVERITY_EXPIRED: &str = "Vencido";
pub const ALT_SEVERITY_CRITICAL: &str = "Crítico";
pub const ALT_SEVERITY_UPCOMING: &str = "Próximo";
pub const ALT_OVERDUE_BY: &str = "Vencido há";
pub const ALT_DUE_TODAY: &str = "Vence hoje";
pub const ALT_DAYS: &str = "dias";
pub const ALT_DETRAN_LINK: &str = "Consultar no Detran";
pub const ALT_MARK_PAID: &str = "Marcar como pago";
pub const ALT_PAID: &str = "Pago";
pub const ALT_ERR_LABEL: &str = "Informe uma descrição.";
pub const ALT_ERR_DATE: &str = "Data inválida.";
pub const ALT_ERR_NO_VEHICLE: &str = "Cadastre um veículo primeiro.";

// Document errors
pub const DOC_ERR_NAME: &str = "Informe o nome do documento.";
pub const DOC_ERR_DATE: &str = "Data inválida.";
pub const DOC_ERR_NO_VEHICLE: &str = "Cadastre um veículo primeiro.";
