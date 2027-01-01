//! Japanese.

use crate::catalogue::{Catalogue, Phrases};
use crate::locale::Locale;

pub(crate) struct Japanese;

impl Phrases for Japanese {
    fn signed_in_as(&self, name: &str) -> String {
        format!("{name} としてサインイン中")
    }

    fn will_sign_in_as(&self, name: &str) -> String {
        format!("{name} としてサインインします。")
    }

    fn accounts_caption(&self, count: usize) -> String {
        format!("閲覧できるアカウント({count} 件)")
    }

    fn unlinked_tickets(&self, count: u32) -> String {
        format!(
            "{count} 件のサポートチケットがアカウントに紐付いていません。どのアカウントにも集計されていません。"
        )
    }

    fn limit_unlinked_number(&self, count: u32) -> String {
        format!("この組織では、{count} 件のサポートチケットがアカウントに紐付いていません。")
    }

    fn window_note(&self, days: u64, end: &str) -> String {
        format!("期間は {end} までの {days} 日間です。")
    }

    fn signal_summary_raised(&self, at_start: u32, at_end: u32, days: u64, end: &str) -> String {
        format!(
            "未解決の高優先度チケットが、{end} までの {days} 日間で {at_start} 件から {at_end} 件に増えました。"
        )
    }

    fn signal_summary_not_raised(
        &self,
        at_start: u32,
        at_end: u32,
        days: u64,
        end: &str,
    ) -> String {
        format!(
            "未解決の高優先度チケットは、{end} までの {days} 日間の開始時点で {at_start} 件、終了時点で {at_end} 件です。"
        )
    }

    fn rule_conditions(&self, min_increase: u32, min_open: u32, days: u64) -> String {
        format!(
            "サポートデータの最終受信までの {days} 日間を比較します。この期間に未解決の高優先度チケットが {min_increase} 件以上増え、かつ期間の終了時点で {min_open} 件以上が未解決のときに、シグナルを表示します。"
        )
    }

    fn rule_version(&self, key: &str, version: u32) -> String {
        format!("ルール {key}(バージョン {version})")
    }

    fn evaluated_at(&self, date_time: &str) -> String {
        format!("評価日時:{date_time}")
    }

    fn data_received(&self, date_time: &str) -> String {
        format!("サポートデータの最終受信:{date_time}")
    }

    fn data_stale_warning(&self, days: u64, date_time: &str) -> String {
        format!(
            "注意:サポートデータの最終受信は {days} 日前({date_time})です。この結果はその時点の状態を示しており、最新でない可能性があります。"
        )
    }

    fn evidence_caption(&self, count: usize) -> String {
        format!("このシグナルが集計したチケット({count} 件)")
    }

    fn source(&self, name: &str) -> String {
        format!("データ元:{name}")
    }

    fn received(&self, date_time: &str) -> String {
        format!("受信:{date_time}")
    }

    fn timeline_limited(&self, shown: usize) -> String {
        format!("直近 {shown} 件のタッチポイントを表示しています。")
    }

    fn error_forbidden_body(&self, permission: &str) -> String {
        format!("この組織でのあなたのロールには、次の権限が含まれていません:{permission}")
    }

    fn error_reference(&self, reference: &str) -> String {
        format!("参照番号:{reference}")
    }

    fn date(&self, year: u16, month: u8, day: u8) -> String {
        format!("{year}年{month}月{day}日")
    }

    fn date_time_utc(&self, year: u16, month: u8, day: u8, hour: u8, minute: u8) -> String {
        format!("{} {hour:02}:{minute:02} UTC", self.date(year, month, day))
    }
}

impl Catalogue for Japanese {
    fn locale(&self) -> Locale {
        Locale::Ja
    }

    fn between_sentences(&self) -> &'static str {
        ""
    }
}
