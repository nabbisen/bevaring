//! The catalogue: every text of the interface, as a method.
//!
//! [`Texts`] holds the fixed texts, written once as a table with both
//! languages side by side. [`Phrases`] holds the texts that take values.
//! [`Catalogue`] is both. Each locale implements all of it; nothing has a
//! default.

use crate::en::English;
use crate::ja::Japanese;
use crate::locale::Locale;

#[cfg(test)]
mod tests;

macro_rules! texts {
    ($( $name:ident: $en:literal, $ja:literal; )*) => {
        /// The fixed texts of the interface.
        pub trait Texts {
            $(
                #[doc = concat!("English: \"", $en, "\".")]
                fn $name(&self) -> &'static str;
            )*
        }

        impl Texts for English {
            $( fn $name(&self) -> &'static str { $en } )*
        }

        impl Texts for Japanese {
            $( fn $name(&self) -> &'static str { $ja } )*
        }

        /// Every fixed text: its name, the English text and the Japanese
        /// text. Tests use it to check each text against the content rules.
        pub const STATIC_TEXTS: &[(&str, &str, &str)] = &[
            $( (stringify!($name), $en, $ja), )*
        ];
    };
}

texts! {
    // --- frame -----------------------------------------------------------
    product_name: "Bevaring", "Bevaring";
    skip_to_main: "Skip to main content", "本文へスキップ";
    main_navigation: "Main", "メインナビゲーション";
    breadcrumb: "Breadcrumb", "パンくずリスト";
    language: "Language", "言語";
    organizations: "Organizations", "組織一覧";
    organization: "Organization", "組織";
    accounts: "Accounts", "アカウント";
    times_are_utc: "All times are shown in UTC.", "時刻はすべて UTC で表示しています。";
    demonstration_notice:
        "Demonstration data. Every company and person shown here is fictional.",
        "デモ用データです。表示されている会社と人物はすべて架空のものです。";
    environment_notice_title: "Demonstration environment.", "デモ用の環境です。";
    environment_notice:
        "Sign-in here is for demonstration and does not protect data like a real service. Do not enter real customer data.",
        "ここでのサインインはデモ用であり、実際のサービスのようにはデータを保護しません。実際の顧客データを入力しないでください。";

    // --- home ------------------------------------------------------------
    home_title: "Your organizations", "所属している組織";
    home_empty:
        "You are not a member of any organization.",
        "所属している組織がありません。";
    home_no_pages_for_role:
        "There is no page for this role yet.",
        "このロール向けのページはまだありません。";

    // --- roles -----------------------------------------------------------
    role_csm: "Customer Success Manager", "カスタマーサクセスマネージャー";
    role_cs_manager: "Customer Success team manager", "カスタマーサクセス部門マネージャー";
    role_integration_operator: "Integration operator", "連携運用担当者";
    role_tenant_admin: "Organization administrator", "組織管理者";
    role_read_only: "Read-only member", "閲覧のみのメンバー";

    // --- account list ----------------------------------------------------
    column_account: "Account", "アカウント";
    column_signal: "Signal", "シグナル";
    column_open_at_start: "Open high-priority tickets, start of window", "未解決の高優先度チケット(期間の開始時点)";
    column_open_at_end: "Open high-priority tickets, end of window", "未解決の高優先度チケット(期間の終了時点)";
    accounts_empty:
        "No accounts are visible to you in this organization.",
        "この組織で閲覧できるアカウントはありません。";
    not_applicable: "Not available", "該当なし";

    // --- signal states ---------------------------------------------------
    signal_raised: "Signal raised", "シグナルあり";
    signal_not_raised: "No signal", "シグナルなし";
    signal_not_evaluable: "Cannot be evaluated", "評価できません";
    data_stale: "Data may be out of date", "データが古い可能性があります";

    // --- account detail --------------------------------------------------
    signal_heading:
        "Signal: unresolved high-priority support issues",
        "シグナル:未解決の高優先度サポート案件";
    signal_no_support_data:
        "This signal cannot be evaluated, because no support data has been received for this organization. This does not mean that the account is doing well.",
        "この組織のサポートデータをまだ受信していないため、このシグナルは評価できません。アカウントの状態が良好であることを示すものではありません。";
    signal_conditions_not_met:
        "The conditions of the signal are not met.",
        "シグナルの条件を満たしていません。";
    signal_stale_not_raised:
        "The conditions of the signal were not met when data was last received. This does not mean that the account is doing well now.",
        "データの最終受信時点ではシグナルの条件を満たしていません。現在のアカウントの状態が良好であることを示すものではありません。";
    rule_heading: "How this signal is determined", "このシグナルの判定方法";
    limits_heading: "What this signal does not tell you", "このシグナルからは分からないこと";
    limit_priority_history:
        "It uses the latest priority recorded for a ticket. A ticket that was escalated later counts as high-priority from the day it was opened.",
        "チケットに記録されている最新の優先度を使います。後から優先度が上がったチケットも、起票日から高優先度として数えます。";
    limit_unlinked:
        "A ticket that is not linked to an account is not counted for any account.",
        "アカウントに紐付いていないチケットは、どのアカウントにも集計されません。";
    limit_not_a_prediction:
        "It observes support demand. It does not measure satisfaction and does not predict a renewal.",
        "サポート需要を観測するものです。満足度を測るものでも、契約更新を予測するものでもありません。";
    evidence_heading: "Evidence", "根拠";
    evidence_empty: "No ticket was counted.", "集計対象のチケットはありません。";
    column_ticket: "Ticket", "チケット";
    column_priority: "Priority", "優先度";
    column_opened: "Opened", "起票日時";
    column_resolved: "Resolved", "解決日時";
    column_counted_as: "Counted as", "集計区分";
    column_source: "Source", "データ元";
    not_resolved: "Not resolved", "未解決";
    role_opened_in_window: "Opened in the window, open at its end", "期間内に起票、終了時点で未解決";
    role_open_before_window: "Open before the window, open at its end", "期間の前から未解決、終了時点でも未解決";
    role_resolved_in_window: "Open before the window, resolved in it", "期間の前から未解決、期間内に解決";
    priority_low: "Low", "低";
    priority_normal: "Normal", "中";
    priority_high: "High", "高";
    priority_urgent: "Urgent", "緊急";

    // --- timeline --------------------------------------------------------
    timeline_heading: "Timeline", "タイムライン";
    timeline_empty:
        "No touchpoints have been recorded for this account.",
        "このアカウントのタッチポイントはまだ記録されていません。";
    touchpoint_ticket_opened: "Support ticket opened", "サポートチケット起票";
    touchpoint_ticket_resolved: "Support ticket resolved", "サポートチケット解決";
    touchpoint_meeting: "Meeting", "ミーティング";
    touchpoint_usage_observation: "Usage observation", "利用状況の観測";

    // --- permissions, as a person reads them -----------------------------
    permission_account_read: "view accounts", "アカウントの閲覧";
    permission_evidence_read: "view touchpoints and tickets", "タッチポイントとチケットの閲覧";
    permission_signal_read: "view signals", "シグナルの閲覧";

    // --- errors ----------------------------------------------------------
    error_not_found_title: "Not found", "見つかりません";
    error_not_found_body:
        "The page does not exist, or you do not have access to it.",
        "ページが存在しないか、アクセスする権限がありません。";
    error_unauthenticated_title: "Sign-in required", "サインインが必要です";
    error_unauthenticated_body:
        "You are not signed in, and this environment has no sign-in method yet.",
        "サインインしていません。この環境にはまだサインイン方法がありません。";
    error_unauthenticated_development_body:
        "You are not signed in. Open the sign-in link that the development server printed when it started.",
        "サインインしていません。開発サーバーの起動時に表示されたサインイン用リンクを開いてください。";
    error_unauthenticated_no_user_body:
        "The development user is not an active user in this database. Load the demonstration data, or start the server as another user.",
        "開発用ユーザーは、このデータベースの有効なユーザーではありません。デモ用データを読み込むか、別のユーザーとしてサーバーを起動してください。";
    error_forbidden_title: "Access denied", "アクセスできません";
    error_method_title: "Method not allowed", "許可されていないメソッドです";
    error_method_body:
        "This address does not accept this kind of request.",
        "このアドレスは、この種類のリクエストを受け付けていません。";
    error_bad_request_title: "Bad request", "不正なリクエストです";
    error_bad_request_body:
        "The request could not be understood.",
        "リクエストを解釈できませんでした。";
    error_unavailable_title: "Temporarily unavailable", "一時的に利用できません";
    error_unavailable_body:
        "The service could not complete the request. Please try again in a moment.",
        "リクエストを完了できませんでした。しばらくしてからもう一度お試しください。";
    error_internal_title: "Something went wrong", "問題が発生しました";
    error_internal_body:
        "The request could not be completed. The problem has been recorded.",
        "リクエストを完了できませんでした。問題は記録されています。";
    back_to_start: "Back to the start page", "最初のページへ戻る";

    // --- sign-in ---------------------------------------------------------
    signed_in_title: "Signed in", "サインインしました";
    signed_in_body:
        "You are signed in on this development server.",
        "この開発サーバーにサインインしました。";
    continue_to_start: "Continue to the start page", "最初のページへ進む";
    sign_in_title: "Sign in to this demonstration", "このデモ環境にサインイン";
    sign_in_button: "Sign in", "サインイン";
}

/// The texts of the interface that take values.
pub trait Phrases {
    /// Who is signed in.
    fn signed_in_as(&self, name: &str) -> String;
    /// Who a press of the button of the sign-in page signs in.
    fn will_sign_in_as(&self, name: &str) -> String;
    /// The caption of the account table, with the number of accounts.
    fn accounts_caption(&self, count: usize) -> String;
    /// The notice about support tickets that are linked to no account.
    fn unlinked_tickets(&self, count: u32) -> String;
    /// How many support tickets of the organization are linked to no
    /// account, as the sentence that follows the rule `limit_unlinked`.
    /// It does not state the rule again.
    fn limit_unlinked_number(&self, count: u32) -> String;
    /// The comparison window, as a table note: its length in days and
    /// the instant it ends at.
    fn window_note(&self, days: u64, end: &str) -> String;
    /// The summary of a raised signal: the counts at the start and at the
    /// end of the window, its length in days and the instant it ends at.
    fn signal_summary_raised(&self, at_start: u32, at_end: u32, days: u64, end: &str) -> String;
    /// What was observed when the signal is not raised, with the same
    /// values.
    fn signal_summary_not_raised(&self, at_start: u32, at_end: u32, days: u64, end: &str)
    -> String;
    /// Which period the signal compares, and the conditions under which it
    /// is raised.
    fn rule_conditions(&self, min_increase: u32, min_open: u32, days: u64) -> String;
    /// The rule and its version.
    fn rule_version(&self, key: &str, version: u32) -> String;
    /// When the signal was evaluated.
    fn evaluated_at(&self, date_time: &str) -> String;
    /// When support data was last received, for fresh data.
    fn data_received(&self, date_time: &str) -> String;
    /// The warning about stale support data.
    fn data_stale_warning(&self, days: u64, date_time: &str) -> String;
    /// The caption of the evidence table, with the number of tickets.
    fn evidence_caption(&self, count: usize) -> String;
    /// The source of a touchpoint.
    fn source(&self, name: &str) -> String;
    /// When a touchpoint was received.
    fn received(&self, date_time: &str) -> String;
    /// The note that only the most recent touchpoints are shown.
    fn timeline_limited(&self, shown: usize) -> String;
    /// The explanation of a missing permission.
    fn error_forbidden_body(&self, permission: &str) -> String;
    /// The reference a person quotes when asking for help.
    fn error_reference(&self, reference: &str) -> String;
    /// A calendar date.
    fn date(&self, year: u16, month: u8, day: u8) -> String;
    /// A calendar date and a time of day in UTC, with the zone named.
    fn date_time_utc(&self, year: u16, month: u8, day: u8, hour: u8, minute: u8) -> String;
}

/// Every text of the interface in one locale.
pub trait Catalogue: Texts + Phrases {
    /// The locale of this catalogue.
    fn locale(&self) -> Locale;

    /// What stands between two sentences that follow each other on one
    /// line: a space in English, nothing in Japanese, where the full stop
    /// carries its own space.
    fn between_sentences(&self) -> &'static str;
}

/// The catalogue of a locale.
#[must_use]
pub fn catalogue(locale: Locale) -> &'static dyn Catalogue {
    match locale {
        Locale::En => &English,
        Locale::Ja => &Japanese,
    }
}
