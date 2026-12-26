# ソフトウェア開発に活かせる現代の一次資料集

古典パズル集の姉妹編。実際に作られたシステムの設計判断と失敗の型を、一次資料（障害報告書・論文・RFC・パターン集・技術書・他分野の知見）から学ぶための教材である。特定のプロジェクトに依存しない、ソフトウェア開発全般に向けた一般論として書かれている。

## 使い方

- 設計レビューの前に、関係するカテゴリを1つ読む。特に障害報告書は「自分の設計は同じ壊れ方をしないか」の点検表になる。
- 新しい技術を採用するときは、その原典（論文・RFCなど）と、実際に運用した組織の障害報告書を対で読む。設計上の想定と運用の現実との差が見える。
- 他分野（ゲーム・建築・軍事・生物・経済・職人の段取り）の章は、ソフトウェアの言葉だけで考えて行き詰まったときに、視点を変えるために使う。
- 各項目は「内容／核心／教え／出典」の4行で構成する。「内容」は何が起きたか・何が書かれているか、「核心」は問題や主張の要点、「教え」は自分の開発への活かし方、「出典」は原典への入口である。
- 要約だけで分かったつもりにならず、気になった項目は原典を読む。

## 見取り図

全250項目・12カテゴリ。大きく3つの層に分かれる。

1. **壊れ方の記録**（障害報告書）— 実システムがどう壊れ、なぜ広がり、どう直したか。
2. **設計判断の原典**（論文・RFC・パターン集・技術書）— 制約の中でなぜその形を選んだか。
3. **他分野の型**（ゲーム・建築・軍事・生物・経済・職人）— ソフトウェアの外で磨かれた、制約と段取りの知恵。

---

## 1. 障害報告書ポストモーテム

### 1. AWS S3 us-east-1障害 2017-02-28（Amazon S3 Disruption in US-EAST-1）
- 内容: 運用コマンドの入力ミスで、S3のindex／placement subsystemを支えるサーバーが想定より大量に切り離された。大規模リージョンでは長年全面再起動しておらず、復旧に約4時間かかった。ステータスダッシュボードの更新機能もS3に依存しており、告知が遅れた。
- 核心: 破壊的操作に十分なガードレールがなく、単一コマンドの誤りが広範囲に波及した。普段使わない復旧経路（全面再起動）は、障害時に初めて試すと想定外の遅さを露呈する。
- 教え: 削除・縮小のような破壊的操作には上限・確認・段階実行を付け、監視・告知の仕組みは監視対象から独立させる。
- 出典: https://fin1te.com/outages/aws-s3-2017

### 2. AWS Kinesis障害 2020-11-25（Amazon Kinesis Event in US-EAST-1）
- 内容: 容量追加を契機に、Kinesisのフロントエンドサーバー群がOSのスレッド上限を超えて不安定化した。CognitoやCloudWatchなど依存サービスへ連鎖し、ステータス更新用の内部ツールも影響を受けた。
- 核心: 容量追加という「良くする変更」が、隠れていた資源上限を踏んで障害の引き金になった。障害の告知手段も、依存の連鎖によって同じ故障域に入っていた。
- 教え: スケールアップも変更であり、上限値（スレッド・接続・ファイルディスクリプタ）への接近を事前に測る。運用ツールは本番の故障域と分離する。
- 出典: https://aws.amazon.com/id/message/11201/

### 3. AWS DynamoDB障害 2025-10-19〜20（Amazon DynamoDB DNS Issue）
- 内容: DNS管理自動化に潜んでいた競合条件により、us-east-1のリージョンエンドポイントのDNSレコードが空になった。自動修復が働かず手動対応が必要となり、DynamoDBに依存する多くのサービスへ波及した。
- 核心: 自動化同士の競合という、稀なタイミングでのみ現れる不具合が潜伏していた。異常状態を戻すはずの自動化が、その異常な状態自体に阻まれた。
- 教え: 自動化は競合を前提に設計し、古い計画の適用や異常値（空・ゼロ）の書き込みを検証で止める。自己修復経路は通常経路と独立にテストする。
- 出典: https://aws.amazon.com/message/101925/

### 4. AWS DynamoDB障害 2015-09-20（Amazon DynamoDB Service Disruption）
- 内容: 短時間のネットワーク障害の後、多数のストレージサーバーが担当パーティション情報を一斉に要求し、内部のメタデータサービスが過負荷になった。情報を取得できないストレージサーバーは要求の受付を止め、その再試行が過負荷を持続させた。
- 核心: ネットワーク回復後の一斉要求と内部の再試行が、障害を自己持続させた。メタデータという制御系の詰まりがデータ系を止めた。
- 教え: 再試行には指数バックオフ・ジッタ・回数制限を設け、復旧直後の負荷を想定して制御系の容量と流量制限を設計する。
- 出典: https://aws.amazon.com/message/5467D2/

### 5. AWS ELB障害 2012-12-24（Amazon Elastic Load Balancing Disruption）
- 内容: 保守用の処理が誤って本番環境に対して実行され、ELBのstate dataの一部が論理削除された。一部のロードバランサが正しく動作しなくなり、Netflixなどの利用者に影響が出た。
- 核心: 保守用処理と本番データの境界が弱く、論理削除でもサービス影響へ直結した。状態を持つ基盤では、状態の喪失が機能の喪失になる。
- 教え: 保守・掃除処理には最小権限・ドライラン・削除猶予を持たせ、状態データは復元可能な形で別に保持する。
- 出典: https://aws.amazon.com/message/680587

### 6. AWS us-east-1障害 2021-12-07（AWS US-East-1 Outage, December 2021）
- 内容: 自動スケーリングを契機に内部ネットワークのクライアントの接続が急増し、内部網と主要網をつなぐ機器が輻輳した。バックオフの潜在的な不具合で再試行が輻輳を維持し、監視データも得にくくなった。
- 核心: 内部の接続増加がネットワーク機器の処理能力を超え、再試行の増幅で自己持続する輻輳になった。観測系が同じ基盤に依存し、状況把握まで難しくなった。
- 教え: 内部通信にも接続数・再試行の上限とバックオフを設計し、観測系は本番トラフィックと故障域を分ける。
- 出典: https://www.whoissleeping.com/articles/aws-us-east-1-outage-december-2021

### 7. Google認証障害 2020-12-14（Google User ID Service Quota Outage）
- 内容: 旧quotaシステムがUser ID Serviceの使用量を0と誤報告し、猶予期間の満了後にquotaが自動削減された。Paxosリーダーが書き込めなくなり、認証を要する多数のサービスが約47分間影響を受けた。
- 核心: 誤った計測値（0）が「使われていない」と解釈され、自動的に容量を奪う方向へ働いた。多くのサービスの前提である認証が、共通の依存点になっていた。
- 教え: 計測の異常値で自動的に資源を減らさない。ゼロや欠測は「不明」として扱い、大幅な削減には人間の確認を挟む。
- 出典: https://status.cloud.google.com/incidents/cFXPsFUnUELR8U2bQeGz

### 8. Google Cloudネットワーク輻輳 2019-06-02（Google Cloud Network Congestion）
- 内容: 保守作業に伴う小範囲向けの変更が、設定不備と自動化ソフトウェアのバグにより広範囲へ適用され、network control planeのジョブが停止された。複数リージョンでネットワーク容量が不足し、多数のサービスが数時間劣化した。
- 核心: 変更の適用範囲（blast radius）の誤りが、制御系そのものを削った。制御系の停止は、時間差でデータ系の容量不足と輻輳として跳ね返る。
- 教え: 変更は適用範囲を明示して機械的に制限し、段階展開と自動ロールバックを持つ。制御系は保守作業中も必要な冗長性を保つ。
- 出典: https://gcpdown.com/outages/google-cloud-network-congestion-june-2019

### 9. Cloudflare制御系障害 2023-11-02（Post-Mortem on Cloudflare Control Plane and Analytics Outage）
- 内容: 主要データセンターの電源障害により、control planeとanalyticsが停止した。複数拠点での高可用構成を採っていたが、一部のサービスが停止した拠点だけに依存していた。ネットワーク／セキュリティサービス自体は継続した。
- 核心: 隠れた単一拠点依存が残り、冗長化が想定どおりに効かなかった。一方、データ系と制御系の分離により、顧客トラフィックの処理は守られた。
- 教え: 冗長化は「何が同時に落ちるか」を明示し、拠点を丸ごと止める試験で検証する。制御系が落ちてもデータ系が動き続ける分離は被害を限定する。
- 出典: https://blog.cloudflare.com/post-mortem-on-cloudflare-control-plane-and-analytics-outage

### 10. Cloudflare DNSデータベース削除（Post Mortem: The Ugly, the Bad, the Good）
- 内容: 障害対応の診断作業中に、primary DNS databaseを誤って削除した。新しいDNS基盤がその誤りを高速に伝播し、被害が広がった。
- 核心: 障害対応中の手作業が第二の障害を生み、高速な伝播機構が誤りも高速に広げた。速さは、正しさの検証とセットでなければ危険になる。
- 教え: 高速な伝播・同期には、誤りを止める検証と巻き戻しを対にする。障害対応中の破壊的操作は特に慎重に扱う。
- 出典: http://blog.cloudflare.com/post-mortem-the-ugly-the-bad-the-good#the-ugly

### 11. Cloudflare Flowspecルール障害 2013-03-03（Today's Outage Post Mortem）
- 内容: DDoS攻撃対策として、通常あり得ない巨大なパケット長を条件とするFlowspecルールを配布したところ、JuniperルーターがRAMを使い果たしてクラッシュした。自社ネットワーク全体が約1時間停止した。
- 核心: 防御設定の入力値が機器の実装上の不具合を踏み、想定外の資源消費を起こした。設定の安全性は意味だけでなく、受け手の実装限界でも決まる。
- 教え: 外部機器へ渡す設定値は妥当な範囲かを検証し、まず小さな範囲で試す。防御機構自体が障害の原因になり得る。
- 出典: https://blog.cloudflare.com/todays-outage-post-mortem-82515

### 12. Cloudflare backbone障害 2020-07-17（Cloudflare Outage on July 17, 2020）
- 内容: backboneの混雑緩和のためにAtlantaのルーター設定を変更した際、誤りにより全BGP経路がbackboneへ漏れた。local-preferenceの関係でトラフィックがAtlantaへ集中し、backboneに接続する拠点が約27分間影響を受けた。
- 核心: 一拠点の設定ミスが、経路選択の仕組みを通じて全体のトラフィックを吸い込んだ。経路制御は局所の誤りを広範囲に増幅する。
- 教え: 経路・振り分けの設定変更は影響範囲を事前に検証し、受け入れる経路数の上限と、異常な集中を切り離す仕組みを設ける。
- 出典: https://blog.cloudflare.com/cloudflare-outage-on-july-17-2020

### 13. Cloudflare BGP障害 2022-06-21（Cloudflare Outage on June 21, 2022）
- 内容: BGP policyのterm並び替えで、site-local prefixの広告がREJECT-THE-RESTより下になり、主要19拠点が到達不能になった。段階展開では、新アーキテクチャの拠点が最終段階まで対象に含まれていなかった。
- 核心: 順序に意味がある設定で、並び替えが意味の変更になった。段階展開をしても、初期対象が本番の多様性を代表していなければ問題を検知できない。
- 教え: 順序依存の設定では、並び替えも意味の変更としてレビューする。カナリア対象はアーキテクチャの種類ごとに選ぶ。
- 出典: https://blog.cloudflare.com/cloudflare-outage-on-june-21-2022

### 14. Cloudflare WAF正規表現障害 2019-07-02（Cloudflare Regex Outage）
- 内容: WAFルールの正規表現が過剰なバックトラッキングを起こし、HTTP/HTTPSを処理するCPUが世界中で枯渇して、約27分間の障害になった。CPU使用の保護機構は以前のリファクタで誤って外れており、ルールは段階展開なしに全世界へ配布された。
- 核心: 入力長に対して処理量が急増する正規表現、保護機構の欠落、全世界一斉配布が重なった。リファクタで安全装置が静かに消えていた。
- 教え: 正規表現・パーサには実行時間の上限を付けるか、計算量が保証されたエンジンを使う。設定配布も段階展開し、安全装置には回帰テストを付ける。
- 出典: https://tuugu.dev/blog/cloudflare-regex-outage/

### 15. Cloudflare feature file障害 2025-11-18（Cloudflare November 2025 Outage）
- 内容: ClickHouseの権限変更後、データベース名で絞り込んでいないクエリが重複行を返し、Bot Management用のfeature fileが肥大化した。Rust製proxyが特徴量数の上限超過をunwrap()で処理してpanicし、広範囲でHTTP 5xxが発生した。
- 核心: 上流データの形の変化（重複）を下流が想定しておらず、上限超過がpanicとして現れた。内部生成のファイルが、検証の必要な入力として扱われていなかった。
- 教え: 内部で生成したデータも外部入力と同様に検証し、サイズ・件数の異常時は直前の正常版へ縮退する。unwrapのような即死は入力境界で使わない。
- 出典: https://dev.to/gabrielanhaia/cloudflares-november-2025-outage-a-feature-file-doubled-and-one-unwrap-panicked-6me

### 16. GitHub障害 2018-10-21（October 21 Post-Incident Analysis）
- 内容: 43秒のネットワーク分断を受け、OrchestratorがMySQLのプライマリを米国東海岸から西海岸へフェイルオーバーした。両側に未複製の書き込みが残り、データ保全を優先した結果、約24時間11分の劣化運転となった。
- 核心: 短い分断への自動フェイルオーバーが、両拠点のデータの分岐を生んだ。可用性のための自動判断が、整合性の回復コストを巨大にした。
- 教え: 拠点をまたぐフェイルオーバーは、分断の長さと未複製の書き込みを考慮して慎重に行う。自動化には「待つ」選択肢と、整合性を優先する条件を入れる。
- 出典: https://postmortem.io/incidents/github--2018-10-21--october-21-post-incident-analysis/

### 17. Meta/Facebook障害 2021-10-04（Facebook BGP/DNS Outage 2021）
- 内容: backbone容量を調べるコマンドが意図せず全接続を切断し、それを防ぐはずの監査ツールもバグで止められなかった。DNSサーバーは設計どおりBGP広告を取り下げ、内部ツールも使えなくなり、約6時間停止した。
- 核心: 安全装置（データセンターへ到達できなければ広告を取り下げる）が設計どおり働いた結果、外部からも到達不能になった。運用・復旧経路が本番と同じ故障域にあった。
- 教え: 復旧経路（out-of-band access）は本番ネットワーク・DNSから独立させ、定期的に試す。全拠点で同時に安全装置が働く場合も想定する。
- 出典: https://rca.gg/blog/facebook-outage-2021-bgp-dns

### 18. Meta/Facebook障害 2019-03-13（Facebook Server Configuration Change Outage）
- 内容: サーバー設定の変更が連鎖的な問題を引き起こし、Facebook／Instagram／Messenger等が長時間影響を受けた。公開された説明は短く、詳細な内部要因は明らかにされなかった。
- 核心: 設定変更の影響が、サービスの境界を越えて同時に波及した。詳細が公開されない障害からは、外部の利用者も開発者も学べることが限られる。
- 教え: 設定変更はサービスごとに段階展開し、切り戻し手順を用意する。障害時は分かった範囲を早く正確に伝える。
- 出典: https://techcrunch.com/2019/03/14/facebook-blames-a-misconfigured-server-for-yesterdays-outage/?source=techstories.org

### 19. Fastly障害 2021-06-08（Summary of June 8 Outage）
- 内容: 2021-05-12に配布が始まったソフトウェアの潜在バグを、顧客の正当な設定変更が2021-06-08に発火させた。ネットワークの85%がエラーを返したが、49分以内に95%が正常に復帰した。
- 核心: バグは配布後しばらく眠り、特定条件での正常な操作によって初めて顕在化した。一顧客の設定変更が、共有基盤全体へ波及した。
- 教え: 配布直後に問題がなくても安全とは言えない。設定の組み合わせを検証し、一顧客の影響を隔離し、異常検知と切り戻しを常時働かせる。
- 出典: https://www.fastly.com/blog/summary-of-june-8-outage

### 20. CrowdStrike障害 2024-07-19（CrowdStrike Falcon Content Update Outage）
- 内容: Template Typeは21個の入力を定義したが、センサー側のコードは20個しか渡さず、21番目を実際に使う最初のcontentで範囲外読み取りが起きた。カーネル内での実行と一斉配布が重なり、Microsoftの推計で約850万台のWindows端末が影響を受け、BSOD／boot loopが発生した。
- 核心: 定義と実装の個数不一致という単純な不整合が、検証をすり抜けて最上位権限の実行環境へ一斉配布された。段階展開の欠如が被害規模を広げた。
- 教え: 特権環境で動くものほど、入力検証・段階展開・自動停止を厳格にする。データの更新もコードと同じ基準で扱い、定義と実装の不一致は機械的に検出する。
- 出典: https://dev.to/axrisi/crowdstrike-outage-explained-21-fields-20-slots-85m-blue-screens-3g53

### 21. Azure Storage障害 2024-11-13（Azure Traffic Manager Profile Deletion）
- 内容: Traffic Manager profileの意図しない削除により、Blob／Data Lakeの一部のendpointへ到達できなくなった。失われたのはデータではなく、名前解決・振り分けの設定だった。
- 核心: 振り分け設定という小さな制御情報の削除が、データが無事でも到達性を奪った。制御情報はデータと同じ重さで守る必要がある。
- 教え: 重要な設定オブジェクトには削除保護・猶予期間・復元手段を持たせ、削除前に使用中でないことを確認する。
- 出典: https://azure.status.microsoft/status/history/?trackingId=PSM0-BQ8

### 22. GitLab障害 2017-01-31（GitLab Database Outage Postmortem）
- 内容: 遅延したsecondaryの再同期作業中に、primary DBのデータディレクトリを誤って削除した。5つのバックアップ／レプリケーション手段は確実に機能せず、作業用に偶然取得していた約6時間前のスナップショットから復旧し、その間のDB変更を失った。
- 核心: バックアップが「ある」ことと「復元できる」ことは別である。定期バックアップの失敗に気づく仕組みも働いておらず、障害時に初めて不備が判明した。
- 教え: バックアップは復元訓練で初めて有効と確認できる。破壊的操作では対象ホストを機械的に確認し、緊急時の手作業を減らす。
- 出典: https://postmortem.io/incidents/gitlab--2017-01-31--database-outage-postmortem/

### 23. Atlassian障害 2022-04-05（Atlassian April 2022 Outage Post-Incident Review）
- 内容: 旧アプリの削除作業でapp IDの代わりにsite IDを渡し、削除APIが両方を受け付けたため、775顧客の883サイトを削除した。バックアップはあったが、多数のサイトを一括復旧する手順がなく、復旧に最大14日かかった。
- 核心: 種類の異なるIDをAPIが警告なく受け付ける設計が、誤削除を可能にした。「1件戻せる」と「大量に戻せる」の間には大きな差があった。
- 教え: IDには型・接頭辞で種類を持たせ、削除APIは対象の種類を厳密に検証し、まず論理削除にする。大量復旧の手順と所要時間を事前に測る。
- 出典: https://www.atlassian.com/blog/it-teams/post-incident-review-april-2022-outage

### 24. Slack障害 2021-01-04（Slack AWS Transit Gateway Overload）
- 内容: 年始の利用急増にAWS Transit Gatewayのスケールが追いつかず、パケットロスが発生した。待ち時間の増加でCPU使用率が下がり、autoscalerがサーバーを減らした。監視ダッシュボードも同じ経路に依存し、使えなくなった。
- 核心: ネットワークの遅延で見かけの負荷が下がり、自動スケーリングが逆方向に働いた。判断に使う指標が、障害そのものに歪められていた。
- 教え: 自動スケーリングの指標は、障害時にどう歪むかを考えて選ぶ。監視経路は本番経路と分離する。
- 出典: https://postmortem.io/incidents/slack--2021-01-04--aws-transit-gateway-overload/

### 25. Datadog障害 2023-03-08（Datadog Multiregion Infrastructure Connectivity Issue）
- 内容: OSの自動セキュリティ更新でsystemd-networkdが再起動し、Ciliumが管理する経路を削除した。残っていたlegacy update channelにより、5リージョンの多数のノードへほぼ同時に適用された。
- 核心: 別々のコンポーネントが同じ資源（経路表）を扱い、一方の再起動が他方の設定を消した。リージョンは独立していても、同じ時間帯に走る自動更新が共通の故障要因になった。
- 教え: 共有資源の所有者を明確にし、再起動が他者の設定を消さないことを確認する。OSの自動更新も自社の段階展開の管理下に置く。
- 出典: https://www.datadoghq.com/blog/2023-03-08-multiregion-infrastructure-connectivity-issue/

### 26. Azure Cosmos DB ChaosDB 2021-08（ChaosDB: Azure Cosmos DB Vulnerability）
- 内容: 停止障害ではなく、セキュリティ企業Wizが報告した脆弱性の事例。Cosmos DBのJupyter Notebook機能の複数の設定不備を連鎖させると、他テナントのprimary keyを取得できた。機能の既定有効化と長期鍵が、影響範囲を広げた。
- 核心: 便利機能の既定有効化と強い長期鍵が組み合わさり、境界の不備がテナント越えのアクセスに直結した。個々には小さな設定不備も、連鎖すると重大な侵害経路になる。
- 教え: 新機能は既定オフ・最小権限から始め、鍵は短命・範囲限定にする。テナント境界は一層が破られる前提で多層に守る。
- 出典: https://www.darkreading.com/cloud/chaosdb-researchers-share-technical-details-of-azure-flaw

### 27. Knight Capital誤発注 2012-08-01（SEC Administrative Proceeding: Knight Capital Americas LLC）
- 内容: 新しい注文処理コードを8台のサーバーへ手作業で配布した際、1台だけ更新が漏れた。再利用されたフラグがその1台に残る旧機能を起動し、約45分間の大量誤発注で4億6,000万ドルを超える損失を出した。経緯は2013年の米証券取引委員会（SEC）の命令書に記録されている。
- 核心: 使われなくなったコードの放置、フラグの再利用、配布結果の未検証が重なった。異常を知らせる社内メールは事前に出ていたが、警報として扱われなかった。
- 教え: 不要なコードは削除し、フラグの意味を使い回さない。配布後は全台の版の一致を機械的に確認し、異常時に即座に止める手段を用意する。
- 出典: https://www.sec.gov/Archives/edgar/data/1569391/000119312513401173/d613486dex101.htm

### 28. Roblox障害 2021-10-28〜31（Roblox Return to Service 10/28-10/31 2021）
- 内容: サービス検出などを担うConsulクラスタの性能が劣化し、サービス全体が約73時間停止した。高負荷時に新しいstreaming機能で起きた競合と、内部で使うBoltDBの性能問題が重なっていた。
- 核心: 単一のConsulクラスタに多くの機能が依存し、その不調が全体停止になった。監視系もConsulに依存していたため、原因の特定が難航した。
- 教え: サービス検出のような共通基盤は故障域を分割し、監視系をそこから独立させる。基盤の新機能は、本番相当の負荷で検証してから広げる。
- 出典: https://postmortem.io/incidents/roblox--2022-01-20--return-to-service-oct-2021-outage/

### 29. Google Cloud障害 2025-06-12（Google Cloud Service Control Incident）
- 内容: API要求の認可やquotaを検査するService Controlに、空欄を含むポリシーデータが投入された。データは短時間で全世界へ複製され、新しいコード経路がnull pointerでクラッシュし、多数のサービスのAPIが影響を受けた。
- 核心: 問題のコードは段階展開されていたが、該当経路は特定のデータが来るまで実行されず、feature flagでも保護されていなかった。大規模リージョンでは一斉再起動が下位基盤に負荷を集中させ、復旧を遅らせた。
- 教え: コードだけでなくデータの配布も段階化し、新しい経路はフラグで保護する。不正データでも落ちない処理と、再起動時のランダム化したバックオフを備える。
- 出典: https://status.cloud.google.com/incidents/ow5i3PPK96RduMcb1SsW

## 2. 有名論文（分散システム・DB・ML・暗号・ネットワーク・言語処理系）

### 1. MapReduce（MapReduce: Simplified Data Processing on Large Clusters）
- 内容: DeanとGhemawatの論文（OSDI 2004）。大規模データ処理をmapとreduceの2関数に制限し、並列化・配置・障害時の再実行をruntimeが担う。処理の終盤に残った遅いタスク（straggler）には、backup taskを重複起動して対処する。
- 核心: 表現力を意図的に削ることで、分散実行の難しさを基盤側へ寄せた。利用者は分散処理の詳細を知らなくても書ける。
- 教え: 抽象化の価値は「何をできなくしたか」にも表れる。制限があるからこそ、再実行などの障害対応を自動化できる。
- 出典: http://research.google.com/archive/mapreduce.html

### 2. Bigtable（Bigtable: A Distributed Storage System for Structured Data）
- 内容: Changらの論文（OSDI 2006）。row key／column key／timestampで引く疎な多次元ソートマップとして構造化データを保持する。tablet分割、memtable、不変のSSTable、compaction、単一行のatomicityを組み合わせた。
- 核心: 汎用RDBMSの機能を絞り、行単位の原子性と範囲スキャンに集中してスケールを得た。書き込みはコミットログへの追記とmemtableで受け、後から不変のSSTableへ書き出してcompactionで整理する。
- 教え: ワークロードに合わせて保証を絞ると設計が単純になる。「不変ファイル＋後段の整理」は多くのストレージに共通する構成である。
- 出典: https://research.google.com/archive/bigtable.html

### 3. Dynamo（Dynamo: Amazon's Highly Available Key-value Store）
- 内容: DeCandiaらの論文（SOSP 2007）。可用性を最優先するkey-value storeで、consistent hashing、vector clock、sloppy quorum、hinted handoff、Merkle treeによるanti-entropyを組み合わせた。競合解決は読み取り時に行い、その方法をアプリケーションが選べる。
- 核心: 障害中でも書き込みを受け付け続けること（always writeable）を目標とし、競合した版は複数保持して後で解消する。強い整合性より可用性を選ぶ判断を明示した。
- 教え: 障害時に「止まる」か「競合を抱えて進む」かは設計判断である。後者を選ぶなら、解消手段まで含めて設計する。
- 出典: https://docs.riak.com/riak/kv/2.1.1/learn/dynamo.1.html

### 4. Spanner（Spanner: Google's Globally-Distributed Database）
- 内容: Corbettらの論文（OSDI 2012）。Paxos複製と2相コミットに、時計の不確実性を区間で返すTrueTimeを組み合わせた。commit waitにより、地球規模の分散トランザクションで外部一貫性（external consistency）を実現した。
- 核心: 時計の誤差を隠さず区間として公開し、その不確実性が過ぎるまで待つことで順序を保証した。
- 教え: 不確実性はないふりをせず、幅として明示する。幅が分かれば、待ち時間と引き換えに保証を得られる。
- 出典: https://research.google.com/pubs/archive/39966.pdf

### 5. Raft（In Search of an Understandable Consensus Algorithm）
- 内容: OngaroとOusterhoutの論文（USENIX ATC 2014）。合意をleader election／log replication／safetyに分解し、強いleaderとランダム化した選挙timeoutを採用した。理解しやすさを設計目標に掲げている。
- 核心: multi-Paxosと同等の結果と効率を保ちながら、取り得る状態を減らして理解と実装を容易にすることを狙った。
- 教え: 理解しやすさは品質特性である。複雑な仕組みは、問題の分解と責任の集約で単純化できることが多い。
- 出典: https://raft.github.io/raft.pdf

### 6. Paxos（Paxos Made Simple）
- 内容: Lamportが2001年に発表した、自身の "The Part-Time Parliament"（1998）の平易な解説。proposer／acceptor／learnerの役割と2フェーズ（prepare／accept）により、単一値の合意を要件から順に導く。過半数同士が必ず交わることが安全性の核である。
- 核心: 安全性は故障や遅延があっても保ち、進行（liveness）は単一の代表proposer（leader）の選出に委ねた。合意を繰り返して状態機械複製へ拡張すると、実用システムの土台になる。
- 教え: 守るべき不変条件を先に定め、進行の仕組みは分けて考える。過半数の交わりは、多くの合意方式を支える基本原理である。
- 出典: https://lamport.org/pubs/paxos-simple.pdf

### 7. GFS（The Google File System）
- 内容: Ghemawat、Gobioff、Leungの論文（SOSP 2003）。故障を常態とみなし、64MBの大きなchunk、単一masterによるメタデータ管理、制御とデータの流れの分離を採用した。record appendと緩い一貫性モデルを備える。
- 核心: 汎用ファイルシステムの意味論にこだわらず、大きな逐次読み取りと追記に最適化した。単一masterは設計を単純にした一方、負荷を集中させない工夫と、状態の複製などの可用性対策を必要とした。
- 教え: 実際のアクセスパターンに意味論を合わせると、単純さと性能を両立しやすい。集約する場所と分散する場所を見極める。
- 出典: http://research.google.com/archive/gfs.html

### 8. Kafka（Kafka: a Distributed Messaging System for Log Processing）
- 内容: Kreps、Narkhede、Raoの論文（NetDB 2011）。メッセージをpartitionごとの追記専用ログとして保持し、どこまで読んだか（offset）はbrokerではなくconsumer側が管理する。OSのpage cache、逐次I/O、batching、pull型消費で高スループットを得た。
- 核心: 消費状態をbrokerから切り離し、巻き戻しによる再読・再処理を可能にした。論文時点では複製は将来課題で、配送保証もat-least-onceにとどまると明示している。
- 教え: 保持期間内のログは、再処理の起点になる。状態の持ち主を変えるだけで、再試行の意味が変わる。
- 出典: https://upskill.trilochanprasad.com/paper-track/03-kafka/

### 9. ZooKeeper（ZooKeeper: Wait-free Coordination for Internet-scale Systems）
- 内容: Huntらの論文（USENIX ATC 2010）。ファイルシステム風の階層を持つwait-freeなAPIで、linearizableな書き込みとclientごとのFIFO順序を保証する。watchやephemeral／sequential znodeを使い、調停の仕組みをclient側で組み立てる。
- 核心: ロックやleader選出そのものではなく、それらを組み立てられる基本操作を提供した。読み取りは接続先サーバーがローカルに返すため速いが、古い値を返すことがある。必要ならsyncを併用する。
- 教え: 完成品の機能より、組み合わせ可能な部品のほうが用途が広がることがある。保証の強弱は操作ごとに設計できる。
- 出典: https://pdos.csail.mit.edu/6.824/papers/zookeeper.pdf

### 10. Chubby（The Chubby Lock Service for Loosely-Coupled Distributed Systems）
- 内容: Burrowsの論文（OSDI 2006）。粗粒度のadvisory lockと小容量の信頼できるストレージを、ファイルシステム風インターフェースで提供した。合意プロトコルで選ばれるmaster、lease、ロックの世代を示すsequencerが核である。
- 核心: 各チームに合意アルゴリズムを実装させる代わりに、合意を1つのサービスに集約し、馴染みのあるロックの形で渡した。古いロック保持者からの要求は、受け手がsequencerを検証して拒否できる。
- 教え: 難しい仕組みは集約し、使い慣れた形で提供する。正しさをロックに頼るなら、「古い保持者を弾く」仕組みを添える。
- 出典: https://static.usenix.org/events/osdi06/tech/full_papers/burrows/burrows_html/index.html

### 11. Memcache@Facebook（Scaling Memcache at Facebook）
- 内容: Nishtalaらの論文（NSDI 2013）。memcachedをlook-aside cacheとして使い、更新時はdeleteで無効化し、leaseでstale setとthundering herdを抑えた。mcrouter、地域間の無効化、障害時の代替プールGutterなどの運用機構も含む。
- 核心: 厳密な整合性を求めず、古い値の書き戻しとアクセス集中をleaseという小さな仕組みで緩和した。規模の問題は、アルゴリズムだけでなく運用機構でも解いた。
- 教え: キャッシュは「古さ」と「集中」の両方に備える必要がある。無効化の設計がキャッシュの成否を大きく左右する。
- 出典: https://pdos.csail.mit.edu/6.824/papers/memcache-fb.pdf

### 12. TAO（TAO: Facebook's Distributed Data Store for the Social Graph）
- 内容: Bronsonらの論文（USENIX ATC 2013）。objectsとassociationsに特化した固定APIを持ち、MySQLによる永続化とグラフ構造を理解するキャッシュを組み合わせた。読み取りに最適化し、強い一貫性より可用性と効率を優先した。
- 核心: 汎用クエリを捨て、ソーシャルグラフを点と辺の2つの形に絞ることで、キャッシュ効率と規模を得た。
- 教え: データの形とアクセス方法を固定すると、最適化の余地が大きくなる。汎用性にはコストが伴う。
- 出典: https://cs.brown.edu/courses/csci2390/2019/readings/tao.pdf

### 13. Cassandra（Cassandra: A Decentralized Structured Storage System）
- 内容: LakshmanとMalikの論文（ACM SIGOPS Operating Systems Review 2010）。Dynamoに通じる分散手法（consistent hashing、gossip、quorum）と、Bigtableに似たcolumn familyのデータモデルを組み合わせた。単一障害点を持たず、高い書き込みスループットを狙った。
- 核心: まったく新しいアルゴリズムより、既知の手法を実運用に合わせて合成した点に価値がある。読み取りでは、最寄りの複製で済ませるかquorumを待つかを、必要な一貫性に応じて選べる。
- 教え: 実績のある設計の組み合わせは強力である。保証は一律に固定せず、用途ごとに選べる形にもできる。
- 出典: https://cse.buffalo.edu/~okennedy/courses/papers/cassandra.pdf

### 14. LSM-tree（The Log-Structured Merge-Tree）
- 内容: O'Neilらの論文（Acta Informatica 1996）。書き込みをメモリ上のcomponentに溜め、段階的に大きくなるディスク上のcomponentへrolling mergeで流す。ランダムな書き込みを、まとまった逐次I/Oへ変換する。
- 核心: その場更新をやめ、遅延とバッチ化で書き込みコストを下げる。代わりに、複数componentを調べる読み取りとマージのコストを引き受けた。
- 教え: 書き込み・読み取り・空間の効率はトレードオフの関係にある。どれを優先するかで適した構造が変わる。
- 出典: https://www.cs.umb.edu/~poneil/lsmtree.pdf

### 15. Chord（Chord: A Scalable Peer-to-peer Lookup Service for Internet Applications）
- 内容: Stoicaらの論文（SIGCOMM 2001）。keyを担当nodeへ対応付ける操作だけを提供する分散探索プロトコルで、finger tableにより高い確率でO(log N)ホップで引ける。nodeの参加・離脱・故障にも適応する。
- 核心: 提供する操作を1つに絞り、負荷分散や探索コストをその操作の性質として理論的に分析した。データの保存や複製は上位層に委ねる。
- 教え: 基本操作を絞ると、性質を分析・保証しやすくなる。大きな仕組みは小さな核の上に積む。
- 出典: https://pages.cs.wisc.edu/~suman/courses/640/papers/stoica01sigcomm.pdf

### 16. CAP定理（Brewer's Conjecture and the Feasibility of Consistent, Available, Partition-Tolerant Web Services）
- 内容: GilbertとLynchの論文（ACM SIGACT News 2002）。Brewerが2000年に示した予想を定式化し、メッセージが失われ得る非同期ネットワークでは、線形化可能性（atomic consistency）と可用性を同時に保証できないことを証明した。
- 核心: consistency／availability／partition toleranceの定義を固定して、初めて証明できる定理になった。「3つから2つを選ぶ」という標語より、分断時にどちらを諦めるかの問題と捉えるほうが正確である。
- 教え: トレードオフを語る前に用語を定義する。不可能性の証明は、設計で選べる範囲を明らかにする。
- 出典: https://groups.csail.mit.edu/tds/papers/Gilbert/Brewer2.pdf

### 17. Lamport時計（Time, Clocks, and the Ordering of Events in a Distributed System）
- 内容: Lamportの論文（Communications of the ACM 1978）。happened-before関係を定義し、因果と矛盾しない論理時計と全順序の作り方を示した。物理時計の同期も扱っており、状態機械複製の考え方の源流でもある。
- 核心: 分散システムの出来事には本来、因果に基づく半順序しかないことを示した。単純なカウンタで因果と矛盾しない順序を付けられるが、カウンタの大小だけから因果の有無は判定できない。
- 教え: 順序が必要な場面では、壁時計を素朴に信じず因果を記録する。並行した出来事に、実際の前後関係があると思い込まない。
- 出典: http://lamport.azurewebsites.net/pubs/time-clocks.pdf

### 18. Pregel（Pregel: A System for Large-Scale Graph Processing）
- 内容: Malewiczらの論文（SIGMOD 2010）。頂点中心の計算モデルで、superstepごとに各頂点が前段のメッセージを受け、状態を更新し、次段へ送る。Bulk Synchronous Parallelに着想を得た同期モデルである。
- 核心: 1頂点の振る舞いだけを書かせ、分散と障害対応を基盤へ寄せた。同期によって動作を推論しやすくなる代わりに、遅いworkerを待つ時間が発生する。
- 教え: 局所的な記述から全体を組み立てるモデルは並列化しやすい。同期は、単純さと性能の交換である。
- 出典: https://www.cs.ucdavis.edu/~amenta/f15/pregel.pdf

### 19. Dremel（Dremel: Interactive Analysis of Web-Scale Datasets）
- 内容: Melnikらの論文（VLDB 2010）。ネストしたレコードをrepetition／definition level付きの列形式で保持し、多段の実行ツリーで集計する。1兆行規模のテーブルへの集計クエリを秒単位で実行できると報告した。
- 核心: ネスト構造を保ったまま列指向の利点を得る表現を示し、読むデータ量そのものを減らした。実行面では、分散検索エンジンで使われるserving treeの考え方を取り入れた。
- 教え: 速さは、計算の工夫だけでなく「読まないこと」からも得られる。データ表現は実行方式と一体で設計する。
- 出典: https://vldb.org/pvldb/vol3/R29.pdf

### 20. Spark RDD（Resilient Distributed Datasets: A Fault-Tolerant Abstraction for In-Memory Cluster Computing）
- 内容: Zahariaらの論文（NSDI 2012）。読み取り専用で分割されたコレクションRDDを粗粒度の変換で作り、失われた分割はlineage（来歴）から再計算する。中間データをメモリに保持し、反復処理と対話的分析を高速化した。
- 核心: データの複製ではなく「作り方の記録」を耐障害性の基本に据えた。細粒度の更新を禁じる制限が、少ない記録での回復を可能にした。lineageが長い場合はcheckpointも併用する。
- 教え: 不変性と来歴の記録は、複製とは別の回復手段になる。適切な制限は回復を容易にする。
- 出典: https://15799.courses.cs.cmu.edu/fall2013/static/papers/nsdi_spark.pdf

### 21. Borg（Large-scale Cluster Management at Google with Borg）
- 内容: Vermaらの論文（EuroSys 2015）。宣言的なjob仕様を受け取り、最大で数万台規模のクラスタを管理する。admission control、効率的なtask packing、over-commitment、優先度とpreemptionで高い利用率を実現した。約10年の運用から得た教訓もまとめている。
- 核心: 遅延に敏感な本番jobとバッチjobの同居が、利用率を高める大きな要因だった。管理側のBorgmasterが停止しても、実行中のtaskは動き続ける。
- 教え: 資源の共有と優先度の設計が利用率を左右する。制御系と実行系の分離は、障害時の被害を限定する。
- 出典: https://assets.content-delivery-one.com/previews/0JASo7BJPFwjhdRINHIe5q8TnxYkt9MxCCjns6rU.pdf

### 22. Codd関係モデル（A Relational Model of Data for Large Shared Data Banks）
- 内容: Coddの論文（Communications of the ACM 1970）。データをn項関係の集まりとして表し、正規形と、述語論理に基づく汎用のデータ部分言語という構想を示した。内部表現の変更から利用者やプログラムを守るデータ独立性が主眼である。
- 核心: 「どう格納されているか」と「何が欲しいか」を分離し、後の宣言的問い合わせ言語への道を開いた。格納順序やアクセス経路に依存する、当時の木構造・ネットワーク型システムへの批判でもあった。
- 教え: 論理モデルと物理配置の分離は、変更に強いシステムの土台である。宣言的インターフェースは最適化の自由を生む。
- 出典: https://www.seas.upenn.edu/~zives/03f/cis550/codd.pdf

### 23. ARIES（ARIES: A Transaction Recovery Method Supporting Fine-Granularity Locking and Partial Rollbacks Using Write-Ahead Logging）
- 内容: Mohanらが1992年にACM TODSで発表した回復手法。write-ahead logging、ページごとのLSN、analysis／redo／undoの3パス再起動、compensation log recordを組み合わせ、細粒度ロックと部分ロールバックを両立させた。
- 核心: 未コミットの更新も含めてまず歴史を繰り返し（repeating history）、その後に敗者トランザクションを取り消す順序が正しさの鍵である。取り消し自体もログに書くことで、回復中の再障害に耐える。
- 教え: 回復手順自体が途中で落ちる前提で設計する。何をどの順でログに残すかが正しさを決める。
- 出典: https://people.eecs.berkeley.edu/~brewer/cs262/Aries.pdf

### 24. SQLite設計（SQLite Architecture: Serverless, Single-File Database）
- 内容: サーバーを持たず、データベース全体を単一ファイルに収める組み込みDB（2000年初公開）。table／indexのB-tree、pager、VDBEバイトコード実行で構成される。WALモードでは読み手と書き手が互いを妨げにくくなるが、同時に書けるのは1つだけで、動作中は補助ファイルも使う。
- 核心: 競合相手はクライアント／サーバー型DBではなくfopen()（アプリの自作ファイル形式）だと定め、ゼロ設定・単一ファイル・最小限の依存に徹した。ファイル形式の安定性と膨大なテストが信頼を作った。
- 教え: 解く問題の範囲を正しく定めると設計が決まる。互換性とテストへの投資は地味だが最大の資産になる。
- 出典: https://systeminternals.dev/sqlite/

### 25. Attention（Attention Is All You Need）
- 内容: Vaswaniらが2017年にNIPSで発表したTransformerの原論文。recurrenceとconvolutionを捨て、multi-head self-attentionを中心に、位置ごとの全結合層と位置符号化を組み合わせて系列変換を行った。
- 核心: 系列方向の逐次処理をやめることで学習の並列度を大きく上げ、離れた位置の依存も直接扱えるようにした。代償として、self-attentionの計算量は系列長の二乗で増える。
- 教え: ボトルネックである逐次性を構造ごと取り除くと、扱える規模が変わる。代償（二次コスト）を明示して受け入れる判断が重要である。
- 出典: https://arxiv.org/html/1706.03762v4

### 26. BERT（BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding）
- 内容: Devlinらが2018年に公開し、NAACL 2019で発表した。masked language modelと次文予測で左右両方向の文脈を使う事前学習を行い、少量の出力層を加えて各タスクへfine-tuningする。
- 核心: ラベルなしテキストから汎用表現を学び、タスク固有の学習を小さくした。事前学習＋微調整という先行研究の流れを、双方向モデルで広く定着させた。
- 教え: 汎用基盤を先に作り、用途ごとの差分を小さくする構成は、ソフトウェア全般に応用できる。
- 出典: https://arxiv.org/abs/1810.04805

### 27. AlexNet（ImageNet Classification with Deep Convolutional Neural Networks）
- 内容: Krizhevsky、Sutskever、Hintonが2012年にNIPSで発表した。約120万枚のImageNet画像で約6000万パラメータのCNNをGPU 2枚で学習し、ILSVRC-2012で2位に大差をつけて優勝した。ReLU、dropout、データ拡張が効いた。
- 核心: 手作り特徴量ではなく、データ・計算資源・深いネットワークの組み合わせで表現を学ばせた。規模が性能を左右することを広く印象づけた転換点である。
- 教え: 問題が解けないとき、手法の微調整だけでなく、データと計算の規模を見直すことが突破口になり得る。
- 出典: https://computervisiononline.com/explains/alexnet-paper/

### 28. ResNet（Deep Residual Learning for Image Recognition）
- 内容: Heらが2015年に公開し、CVPR 2016で発表した。層に恒等写像からの残差を学ばせ、shortcut接続で入力を足し戻すことで152層の学習を可能にした。層を増やすと訓練誤差まで悪化するdegradation問題への回答である。
- 核心: 「何もしない」を表現しやすい既定にし、変更分だけを学ばせる定式化が最適化を易しくした。恒等shortcutはパラメータを増やさないため、同規模の通常ネットワークと公平に比較できた。
- 教え: 既定を安全な恒等にし、差分だけを扱う設計は、学習でもソフトウェアでも安定しやすい。
- 出典: https://ar5iv.labs.arxiv.org/html/1512.03385

### 29. Word2Vec（Efficient Estimation of Word Representations in Vector Space）
- 内容: Mikolovらが2013年に発表した。CBOWとskip-gramという単純なモデルで、十億語を超える規模のコーパスから単語ベクトルを高速に学習し、ベクトルの加減算が意味的・文法的な関係を捉えることを示した。
- 核心: 計算の重い非線形隠れ層を捨て、表現力を少し犠牲にして、はるかに多いデータを学習可能にした。単純さが規模を生み、規模が精度を生んだ。
- 教え: 精密なモデルより、大量データで回せる単純なモデルが勝つことがある。計算コストの内訳を見て、支配的な部分を削る。
- 出典: https://arxiv.org/pdf/1301.3781

### 30. GAN（Generative Adversarial Nets）
- 内容: Goodfellowらが2014年にNIPSで発表した。生成器と識別器をminimaxゲームで競わせ、尤度を明示的に計算せずにデータ分布を学ばせる。生成は生成器の1回の順伝播で済む。
- 核心: 「本物らしさ」の判定を別のネットワークに任せ、評価基準そのものを学習させた。理論上の最適点は示されたが、実際の交互最適化は不安定になり得る。
- 教え: 評価基準を固定できない問題では、評価者ごと作る発想が効く。ただし、競わせる系には安定化の設計が別途必要である。
- 出典: https://arxiv.org/pdf/1406.2661v1

### 31. Adam（Adam: A Method for Stochastic Optimization）
- 内容: KingmaとBaが2014年に公開し、ICLR 2015で発表した。勾配の1次・2次モーメントの指数移動平均から、パラメータごとに適応的な更新幅を作る。ゼロ初期化による偏りの補正を含む。
- 核心: 全パラメータ共通の歩幅をやめ、勾配の信号対雑音比に応じて歩幅を自動調整した。実装の単純さと既定値の良さが普及を後押しした。一方、収束しない例があることも後の研究で指摘されている。
- 教え: ほぼ調整なしで動く既定値は採用を後押しする。適応的な制御は、対象ごとのばらつきが大きい場面で効く。
- 出典: https://arxiv.org/pdf/1412.6980v7

### 32. AlphaGo（Mastering the Game of Go with Deep Neural Networks and Tree Search）
- 内容: Silverらが2016年にNatureで発表した。人間の棋譜による教師あり学習と自己対局の強化学習でpolicy networkを、自己対局の局面でvalue networkを訓練し、Monte Carlo tree searchと組み合わせた。19路盤・ハンデなしの対局で、プログラムとして初めてプロ棋士に勝利した。
- 核心: 探索の幅はpolicyで、深さはvalueで絞り、学習と探索を相補的に使った。自己対局により、人間の棋譜だけでは足りない訓練データを大量に作り出した。
- 教え: 学習した直観と探索の組み合わせは強力である。結果を正確に判定できる領域では、自己生成データで改善を回せる。
- 出典: http://www.lamda.nju.edu.cn/IntroAI/PDF/alphago2016.pdf

### 33. Bitcoin（Bitcoin: A Peer-to-Peer Electronic Cash System）
- 内容: Satoshi Nakamoto名義で2008年に公開された。proof-of-workによる分散タイムスタンプ、ハッシュチェーン、最長チェーンの採用で二重支払い問題に対処し、中央管理者なしに取引履歴の合意を作る。
- 核心: 履歴の改竄に計算のやり直しを要求し、誠実なノードが計算能力の過半を占める限り攻撃が追いつきにくいようにした。最終性は確率的で、後続ブロックが積まれるほど覆りにくくなる。
- 教え: 信頼の置き場所は設計できる。ただし、エネルギー・遅延・確率的最終性という代償を正直に数える。
- 出典: https://dn721904.ca.archive.org/0/items/about-my-bitcoin-whitepaper/bitcoin.pdf

### 34. Tor（Tor: The Second-Generation Onion Router）
- 内容: Dingledine、Mathewson、Syversonが2004年にUSENIX Securityで発表した。circuit単位の多層暗号で経路を隠し、perfect forward secrecy、directory server、exit policy、rendezvous pointを組み合わせた。
- 核心: 完全な匿名性ではなく、実用的な低遅延との妥協点を選んだ。通信の両端を観測できる攻撃者による相関攻撃は防げないことを、論文自身が明記している。
- 教え: セキュリティ設計は、脅威モデルと妥協点の明示が本体である。守れない範囲を言えることが信頼になる。
- 出典: https://www.freehaven.net/anonbib/cache/tor-design.html

### 35. Signalプロトコル（Signal Protocol: X3DH and Double Ratchet）
- 内容: オフラインの相手とも鍵合意を開始できるX3DHと、メッセージごとに鍵を進めるDouble Ratchetを組み合わせ、forward secrecyとpost-compromise securityを狙う。鍵合意には、後に耐量子性を加えたPQXDHも導入された。
- 核心: 鍵を絶えず更新し、現在の鍵が漏れても過去の通信は守られ、新しい鍵交換が進めば将来の通信の安全も回復するようにした。非同期通信という現実の制約を前提に設計した。
- 教え: 鍵・資格情報は短命にし、漏洩の影響範囲を時間で区切る。オフラインなどの利用条件を最初から前提に含める。
- 出典: https://ungovernable.tech/kb/signal-protocol/

### 36. Diffie-Hellman（New Directions in Cryptography）
- 内容: DiffieとHellmanが1976年にIEEE Transactions on Information Theoryで発表した。公開鍵暗号とデジタル署名の概念を提示し、離散対数の困難さに基づく鍵交換を具体的に示した。
- 核心: 暗号化鍵と復号鍵を分離するという発想の転換と、事前の秘密共有なしに共通鍵を作る方法で、鍵配送問題に道を開いた。ただし、鍵交換単体は相手を認証しないため、中間者攻撃への対策が別に要る。
- 教え: 問題の定式化自体が発明になる。概念と、動く最小の部品をセットで示すと分野が動く。
- 出典: https://staff.fnwi.uva.nl/c.schaffner/courses/crypto/2011/DiffieHellman76.pdf

### 37. RSA（A Method for Obtaining Digital Signatures and Public-Key Cryptosystems）
- 内容: Rivest、Shamir、Adlemanが1978年にCommunications of the ACMで発表した。大きな2素数の積の因数分解が難しいことを安全性の拠り所に、公開鍵暗号化とデジタル署名の両方を具体的に実現した。
- 核心: 計算は容易だが逆算は難しい関数に、「秘密を知る者だけ戻せる」落とし戸を組み合わせた。生のRSAは決定的で展性があるため、実務では適切なパディングが必須になる。
- 教え: 数学的核と実用形態は別物である。パディングなど周辺の作法まで含めて初めて安全になる。
- 出典: https://eliladder.com/papers/rsa-digital-signatures-public-key/

### 38. TLS 1.3（The Transport Layer Security Protocol Version 1.3, RFC 8446）
- 内容: 2018年発行で、TLS 1.2を定めたRFC 5246を廃止（obsoletes）した。静的RSA鍵交換や古い暗号を除き、公開鍵による鍵交換はすべて前方秘匿性を持つ。1往復のハンドシェイク、AEADのみの暗号化、ServerHello以降のハンドシェイクの暗号化を定めた。
- 核心: 選択肢を削ることで安全を既定に近づけ、形式検証などの分析を標準化と並行して取り込んだ。ただし、PSKのみの再開や0-RTTデータには前方秘匿性がなく、0-RTTにはリプレイの危険も残る。
- 教え: 安全でない選択肢は、設定でなく仕様から消す。性能のために残した例外は、条件と危険を明記する。
- 出典: https://noferi.it/en/blog/tls-1-3-rfc-8446/

### 39. QUIC（QUIC: A UDP-Based Multiplexed and Secure Transport, RFC 9000）
- 内容: 2021年発行。UDP上で複数streamの多重化、stream単位と接続全体のフロー制御、connection IDによる接続移行を定める。TLS 1.3の統合はRFC 9001、損失検出と輻輳制御はRFC 9002が扱う。
- 核心: パケット損失の影響を該当データを運ぶstreamにとどめ、TCPのhead-of-line blockingを避けた。さらにヘッダの多くを保護し、経路上の機器が仕様を固定化してしまう硬直化を防ごうとした。
- 教え: 拡張・進化の余地は初期設計で守る。外から見える部分は依存されるため、公開する範囲を意図して絞る。
- 出典: https://quicwg.org/base-drafts/update-ci/rfc9000.txt

### 40. BBR（BBR: Congestion-Based Congestion Control）
- 内容: GoogleのCardwellらが2016年にACM Queueで発表した。パケット損失ではなく、ボトルネック帯域と往復伝播時間を推定し、送信ペースとinflight量を制御する。過大なバッファによる遅延（bufferbloat）を避けつつ高スループットを狙う。
- 核心: 損失を輻輳の信号とする前提を疑い、経路モデルに基づく推定へ置き換えた。一方、初期版には、損失ベースの方式と共存する際の公平性などの課題が報告されている。
- 教え: 制御に使う信号が、本当に測りたいものかを疑う。新方式は単独の性能だけでなく、既存方式との共存も評価する。
- 出典: https://blog.acolyer.org/2017/03/31/bbr-congestion-based-congestion-control/

### 41. WireGuard（WireGuard: Next Generation Kernel Network Tunnel）
- 内容: Donenfeldが2017年にNDSSで発表した。公開鍵とトンネル内IPの対応づけ（cryptokey routing）を核に、Noise IKに基づくハンドシェイクと固定の暗号スイートでVPNを構成した。論文時点で4000行未満という小ささで、監査しやすさを重視した。
- 核心: 暗号スイートの交渉を捨て、攻撃面と実装の複雑さを削った。代償として、採用した暗号に欠陥が見つかれば全端点の更新が必要になる。
- 教え: 交渉や選択肢は、複雑さと脆弱性の源になる。固定できるものは固定し、更新手段を用意したうえで、コード量を監査可能な範囲に保つ。
- 出典: https://www.wireguard.com/papers/wireguard.pdf

### 42. eBPF検証器（Simple and Precise Static Analysis of Untrusted Linux Kernel Extensions）
- 内容: Gershuniらが2019年にPLDIで発表した。カーネル内で動かす未信頼のeBPFプログラムを、実行前に静的検証する仕組みを扱う。当時のLinux検証器の誤拒否、経路数の増加への弱さ、ループ非対応を課題に挙げ、抽象解釈に基づく別の検証器を提案した。
- 核心: 実行時の監視に頼らず、投入前の静的解析で安全を担保する。実際のeBPFプログラムを調べ、必要な精密さを見極めて、精度と解析コストの釣り合う抽象領域を選んだ。
- 教え: 拡張機構には検証の門番を置く。検証器自体の正しさ・複雑さ・誤拒否も管理対象である。
- 出典: http://seahorn.github.io/papers/ebpf-pldi19.pdf

### 43. Gitオブジェクトモデル（Git Internals: Content-Addressable Object Model）
- 内容: 2005年に登場したGitは、blob／tree／commit／tagを内容のハッシュで識別する不変オブジェクトとして保存し、履歴をcommitのDAGで表す。branchはcommitを指す小さな参照に過ぎない。
- 核心: 論理モデルを差分ではなくスナップショットとし、内容アドレスで整合性検証と重複排除を同時に得た。差分圧縮はpackfileという格納層に閉じ込めた。履歴の書き換えは、新しいオブジェクトの生成と参照の付け替えになる。
- 教え: 不変データと内容アドレスは、共有・検証・キャッシュを単純にする。参照と実体、論理モデルと格納形式を分けると柔軟になる。
- 出典: https://cheatsheets.davidveksler.com/git-internals.html

### 44. LLVM（LLVM: A Compilation Framework for Lifelong Program Analysis and Transformation）
- 内容: LattnerとAdveが2004年にCGOで発表した。SSA形式の共通中間表現を中心に、コンパイル時・リンク時・実行時・アイドル時まで解析と最適化を続ける枠組みを提案した。中間表現は、言語非依存の型システムと、例外処理を実装するための低水準の機構を持つ。
- 核心: 中間表現をプログラムの生涯にわたって保持し、各段階で再利用できる資産にした。共通表現を挟むことで、言語と対象機種の組み合わせごとに処理系を作る負担も抑えられる。
- 教え: 良い中間表現は再利用の要になる。境界の形式を定めることが、部品の組み合わせ可能性を生む。
- 出典: https://llvm.org/pubs/2004-01-30-CGO-LLVM.html

### 45. V8（V8 JavaScript Engine: Hidden Classes and Inline Caches）
- 内容: 動的型付けのオブジェクトにhidden class（V8内部ではMap）を与え、同じ形のオブジェクトでレイアウト情報を共有する。inline cacheが集めた型フィードバックで頻繁に実行されるコードを投機的に最適化し、仮定が外れればdeoptimizeする。こうした技法の源流は、SmalltalkやSelfの処理系研究にある。
- 核心: 実行時の観測に基づいて「型があるかのように」高速化し、仮定が崩れたら安全に戻る仕組みにした。オブジェクトの形の安定性が性能を左右する。
- 教え: 投機と撤退の組み合わせは、動的な対象への定石である。観測に基づく最適化は、仮定の検証とセットで設計する。
- 出典: https://codekairo.com/study-plans/javascript/how-v8-runs-your-code

## 3. RFCと標準化

### 1. 信頼できるバイト列としてのTCP（Transmission Control Protocol / RFC 9293）
- 内容: TCPは、欠落や順序の乱れが起こるIPパケットの上に、順序保証・再送・フロー制御を重ねて「一本の信頼できるバイト列」を提供する。接続の確立から終了までを、両端の状態機械として定義する。RFC 9293（2022年）は1981年のRFC 793を廃止して置き換えた統合版で、輻輳制御の具体的なアルゴリズムはRFC 5681などに分かれている。
- 核心: 信頼性を中継機器ではなく両端に置き、ネットワークを単純に保った。失敗の型は、「送れば届く」前提で再送を設計し、混雑時の再送がさらに混雑を悪化させる輻輳崩壊を招くことである。
- 教え: 保証は、それを最後まで確かめられる端に置く。下層と同じ保証を重ねるなら、下層では防げない失敗が何かを説明できるようにする。
- 出典: https://ftp.funet.fi/rfc/rfc9293.html

### 2. 何も保証しないUDP（User Datagram Protocol / RFC 768）
- 内容: UDPは、ポート番号・長さ・チェックサムだけのヘッダを付ける最小のデータグラム転送で、到達も順序も保証しない。仕様はわずか3ページで、1980年の定義が今も基本仕様として使われている。
- 核心: 「保証しない」こと自体が設計判断であり、遅延を嫌う用途や、保証の仕方を変えたい用途に制御を委ねる。失敗の型は、信頼性が要る場面で再送・順序・輻輳制御を安易に自作し、TCPの劣化コピーを生むことである。
- 教え: 最小の土台は長生きする。ただし、必要な保証を上に積む責任も一緒に引き受ける。
- 出典: https://www.rfc-editor.org/rfc/rfc768.txt

### 3. IPフラグメンテーションの脆さ（IP Fragmentation Considered Fragile / RFC 8900）
- 内容: 大きなIPパケットを分割して運ぶフラグメンテーションは、NATやファイアウォール、負荷分散装置が後続の断片を正しく扱えない、断片が一つ欠けると全体が失われるなど、実運用で壊れやすい。RFC 8900（2020年、BCP 230）はその問題を整理し、上位プロトコルに分割へ依存しない設計を勧める。機能そのものを廃止する文書ではない。
- 核心: 断片にはポート番号などの情報が揃わないため、それを前提にする中継機器とかみ合わない。失敗の型は、下層の自動処理に頼った結果、特定の経路や特定のサイズでだけ通信が消える、再現しにくい障害を生むことである。
- 教え: 途中の自動処理に頼るほど、障害の切り分けは難しくなる。送る側が経路に収まる大きさを決め、途中は単純に保つ。
- 出典: https://www.rfc-editor.org/rfc/rfc8900.pdf

### 4. 階層と委譲でスケールするDNS（Domain Name System / RFC 1034・1035）
- 内容: DNSは名前空間を木構造に分け、ゾーンごとに管理を委譲し、キャッシュとTTLで問い合わせを分散させる。1987年のRFC 1034・1035が、1983年の初版仕様（RFC 882・883）を置き換えた。全件を一つのホスト表（HOSTS.TXT）で配る方式の限界を受けた設計である。
- 核心: 即時の一貫性を求めず、「TTLの範囲なら古くてよい」と割り切ったことがスケールの源泉である。失敗の型は、キャッシュの古さを考慮せずに切り替えを計画し、変更が行き渡るまでの不整合で事故を起こすことである。
- 教え: 規模が要るなら、一貫性をどこで緩めるかを先に決める。緩めた場所には必ず期限を付ける。
- 出典: https://learndns.org/learn/1-2-rfc-1034-1035/

### 5. HTTPの意味論（HTTP Semantics / RFC 9110）
- 内容: RFC 9110（2022年）は、メソッド・ステータスコード・ヘッダなど、HTTPの各バージョンに共通する「意味」を、転送形式から切り離して定義する。GETは安全、PUTやDELETEは冪等といった性質もここで定まる。RFC 7231などを廃止して統合したもので、キャッシュは別文書のRFC 9111が扱う。
- 核心: 意味と運び方を分離したため、HTTP/1.1・2・3と運び方が替わっても意味は共通のまま使える。失敗の型は、GETで状態を変えるなど意味の約束を破り、キャッシュや自動再試行の前提を崩すことである。
- 教え: インターフェースの意味（何が安全か、何を繰り返せるか）を、実装方式より先に固定する。
- 出典: https://rfc-explained.com/en/9110

### 6. テキスト形式のHTTP/1.1（HTTP/1.1 / RFC 9112）
- 内容: HTTP/1.1は、リクエストラインとヘッダをテキストで書く形式で、持続的接続やチャンク転送を備える。RFC 9112（2022年）は、RFC 7230のうちメッセージ構文と接続管理の部分を置き換えた現行仕様である。
- 核心: 人が読める形式は、デバッグと実装のしやすさをもたらす一方、解析の曖昧さを残しやすい。失敗の型は、Content-LengthとTransfer-Encodingの併存や改行の扱いをサーバごとに違って解釈し、リクエストスマグリングなどの脆弱性になることである。
- 教え: 人が読める形式は運用で強い。ただしメッセージの境界の解釈は一通りに定め、曖昧な入力は拒否する。
- 出典: https://safeguard.sh/resources/blog/http-1-1-explained-rfc-9110-and-rfc-9112-messages-and-security

### 7. 基盤としてのHTTP（Building Protocols with HTTP / RFC 9205）
- 内容: 新しいプロトコルの多くは、独自のポートと仕組みを作る代わりに、HTTPの上で動く形を選んできた。プロキシ、TLS、認証、キャッシュといった既存の部品を借りられるからである。その際の指針がRFC 9205（2022年、BCP 56）で、2002年のRFC 3205（On the use of HTTP as a Substrate）を廃止して置き換えた。
- 核心: 普及した基盤に乗ることは、設計の自由度と引き換えに、到達可能性と運用部品を得る取引である。失敗の型は、ステータスコードやメソッドに独自の意味を持たせ、汎用のクライアントや中継機器が正しく動かなくなることである。
- 教え: 新しい仕組みは、既存の通り道に乗せられないかを先に検討する。乗せるなら、基盤の意味を上書きせずに使う。
- 出典: https://alivedise.github.io/backend-engineering-essentials/networking-fundamentals/http-as-a-substrate-for-new-protocols

### 8. 蓄積転送としてのSMTP（Simple Mail Transfer Protocol / RFC 5321）
- 内容: SMTPは、サーバがメールを預かって次へ渡す蓄積転送（ストア・アンド・フォワード）として設計されている。相手が落ちていても、キューに溜めて再試行できる。1982年のRFC 821に始まり、RFC 5321（2008年）がRFC 2821を置き換えた。
- 核心: 「今つながっている」ことを前提にせず、受け取ったサーバが配送か不達通知の責任を引き継ぐ設計が、壊れにくい配送を生んだ。失敗の型は、送信元の名乗りを検証しない素朴な信頼モデルで、SPF・DKIM・DMARCといったなりすまし対策を後付けで重ねることになった。
- 教え: 相手の可用性を前提にしないなら、キュー・再試行・期限と、責任の引き渡し点を最初から設計に入れる。
- 出典: https://rfc-explained.com/en/5321

### 9. メールの拡張形式MIME（Multipurpose Internet Mail Extensions / RFC 2045〜2049）
- 内容: MIMEは、ASCIIテキストを前提としていたメールに、多様な文字コード・添付・多部構成を持ち込む拡張である。本文の形式をヘッダで宣言し、未知の形式の扱い方も定める。本体は1996年のRFC 2045〜2049で、下記出典のRFC 6152は、8ビットのMIME本文を運ぶための関連するSMTP拡張である。
- 核心: 既存の配送網を変えずに、宣言・符号化・フォールバックで拡張し、互換性を保ったまま機能を増やした。失敗の型は、宣言と実体が食い違う入力の解釈差が、表示の崩れや検査のすり抜けにつながることである。
- 教え: 拡張は、知らない相手でも安全に扱える形にする。宣言を信じ切らず、実体との食い違いに備える。
- 出典: https://www.rfc-editor.org/rfc/rfc6152.txt

### 10. 選択肢を削ったTLS 1.3（Transport Layer Security 1.3 / RFC 8446）
- 内容: TLS 1.3（2018年）は、静的RSA鍵交換、古い暗号方式、圧縮、再ネゴシエーションなど、攻撃面になっていた機能を削除し、通常のハンドシェイクを1往復に減らした。RFC 8446は、TLS 1.2を定めたRFC 5246を廃止した。
- 核心: 選べる組み合わせが多いほど、弱い方式へ誘導する攻撃の余地が増える。失敗の型は、互換性のために古い選択肢を残し続け、全体の安全性が最弱の選択肢に引きずられることである。なお、高速化のために加わった0-RTTデータには再送攻撃のリスクがあり、使いどころを選ぶ。
- 教え: 安全な既定値を用意するだけでなく、危険な選択肢そのものを消す。互換性のために残したものは、定期的に見直して切り捨てる。
- 出典: https://rfc.arq.pl/rfc8446.txt

### 11. 委譲のためのOAuth 2.0（The OAuth 2.0 Authorization Framework / RFC 6749）
- 内容: OAuth 2.0（2012年）は、パスワードを第三者に渡さずに「この範囲だけ許可する」アクセストークンを発行する、認可の枠組みである。リソース所有者・クライアント・認可サーバ・リソースサーバの役割分離が骨格になる。OAuth 1.0を記述したRFC 5849を置き換えた。
- 核心: 利用者の資格情報とクライアントに渡す権限を切り離し、権限を範囲と期限で区切った。失敗の型は、広い範囲のトークンを長期間使い回して漏洩時の影響を広げることと、認可の仕組みをそのままログイン（認証）に流用することである。認証には、OpenID Connectのような上位の仕様が要る。
- 教え: 権限は「誰に」だけでなく、「何を・どこまで・いつまで」を決めて渡す。
- 出典: https://asonlinesvc.dev/wiki/oauth

### 12. 認可コード横取り対策のPKCE（Proof Key for Code Exchange / RFC 7636）
- 内容: PKCE（2015年）は、要求ごとに使い捨ての秘密を作り、そのハッシュ値などを認可要求に添え、コード交換時に元の秘密を示させる。認可コードを横取りしても、それだけではトークンに換えられない。固定の秘密を安全に持てないモバイルアプリなどのために作られ、現在はより広いクライアントで推奨されている。
- 核心: 「クライアントは固定の秘密を保持できる」という前提を捨て、要求ごとの秘密で、同じ要求者であることを確かめる。失敗の型は、配布するアプリに埋め込んだ秘密を、秘密のままだと思い込むことである。
- 教え: 配ったものの中の秘密は秘密ではない。環境ごとに「何を隠せるか」を前提として明示する。
- 出典: https://zipkit.dev/glossary/oauth-2-0/

### 13. JWTの落とし穴集（JSON Web Token Best Current Practices / RFC 8725）
- 内容: JWT（RFC 7519）は、署名や暗号化で保護した主張（クレーム）を運ぶ形式だが、アルゴリズムの取り違えや検証の省略が繰り返し脆弱性を生んできた。RFC 8725（2020年、BCP 225）は、既知の攻撃と対策をまとめ、RFC 7519を更新する。
- 核心: 形式が単純でも、検証側が「何を・どの鍵で・どのアルゴリズムで」確かめるかを曖昧にすると破れる。失敗の型は、トークン自身が指定する方式を信じて検証し、攻撃者に検証方法を選ばせることである。
- 教え: 安全性は、署名の有無ではなく検証手順の厳密さで決まる。許可するアルゴリズム・発行者・宛先は、検証側で固定する。
- 出典: https://www.rfc-editor.org/rfc/rfc8725.pdf

### 14. トークンの生死を聞くイントロスペクション（OAuth 2.0 Token Introspection / RFC 7662）
- 内容: イントロスペクション（2015年）は、リソースサーバが認可サーバへ「このトークンは有効か、範囲は何か」を問い合わせる標準の方法である。中身を読めない不透明なトークンでも状態を確認でき、手元の検証だけでは分からない失効も反映できる。
- 核心: 手元で検証を完結させる速さと、失効をすぐ反映する正確さは両立しにくい。問い合わせ結果をキャッシュすれば、その間は古い判断が残る。失敗の型は、失効を確かめる手段のないトークンを長寿命で発行し、漏洩時に止められなくなることである。
- 教え: 速さのために手元で判断するなら、古い判断をいつまで許すかを決める。失効の手段は、発行とセットで設計する。
- 出典: https://www.rfc-editor.org/rfc/rfc7662.txt

### 15. 双方向通信のWebSocket（The WebSocket Protocol / RFC 6455）
- 内容: WebSocket（2011年）は、HTTP/1.1の接続をアップグレードし、サーバからも随時送れる双方向のメッセージ通信に切り替える。本体の仕様はRFC 6455で、下記出典のRFC 9220（2022年）は、HTTP/3上でWebSocketを開始する方法を定めた関連仕様である。
- 核心: 新しい通り道を作らず、既存のHTTP接続からの切り替えとして定義したことで、導入の障壁を下げた。失敗の型は、接続が続く前提で状態を抱え込み、切断・再接続・負荷分散の設計を後回しにすることである。
- 教え: 長生きする接続は状態そのものである。切れたときの復旧手順まで含めて初めて設計になる。
- 出典: https://www.rfc-editor.org/info/rfc9220/

### 16. UDPの上に作り直したQUIC（QUIC: A UDP-Based Multiplexed and Secure Transport / RFC 9000）
- 内容: QUIC（2021年）は、信頼性のある転送をUDPの上に作り直し、複数ストリームの多重化、接続移行、暗号化を一体で定義した。鍵の確立にはTLS 1.3のハンドシェイクを使い（RFC 9001）、損失検出と輻輳制御はRFC 9002が扱う。HTTP/3の土台でもある。
- 核心: TCPでは一つの欠落が後続の全データを待たせるが、QUICは影響を該当ストリームに抑える。ユーザ空間で実装しやすく、OSの更新を待たずに改良できる。失敗の型は、UDPを通さない網、CPU負荷、既存の監視手段が使えないことなど、作り替えに伴う代償を見落とすことである。
- 教え: 層の制約が本質的なら、作り替えも選択肢になる。その際は、失う運用・観測の部品と、つながらない場合の代替経路を数に入れる。
- 出典: https://alivedise.github.io/backend-engineering-essentials/networking-fundamentals/http-as-a-substrate-for-new-protocols

### 17. 契約から生成するgRPC（gRPC Remote Procedure Calls）
- 内容: gRPCは、インターフェース定義からクライアントとサーバのコードを生成し、HTTP/2の上で型付きの遠隔呼び出しとストリーミングを行う。Googleが社内RPC基盤の経験をもとに2015年に公開したオープンソースで、IETFの標準ではない。
- 核心: 契約を単一の定義に寄せ、両側のコードを生成することで、仕様と実装のずれを減らした。失敗の型は、遠隔呼び出しをローカル関数と同じ感覚で扱い、遅延・部分失敗・再試行を設計から落とすことである。
- 教え: 生成で消せるずれは消す。ただし、ネットワーク越しの失敗は型では消えないので、期限と再試行の方針を呼び出しごとに決める。
- 出典: https://glossary.cloud/terms/grpc/

### 18. 番号で互換性を守るProtocol Buffers（Protocol Buffers）
- 内容: Protocol Buffersは、フィールドを番号で識別するバイナリ形式である。Googleが社内で使っていたものを2008年に公開した。読み手は知らない番号を読み飛ばせるため、新旧の読み手と書き手が混在したまま、項目を追加・廃止できる。
- 核心: バイナリ上の互換性の単位を名前ではなく番号とし、廃止した番号を再利用しない規律が進化を可能にした。失敗の型は、番号の再利用や型・意味の付け替えで、古いデータが静かに誤読されることである。
- 教え: 長生きするデータ形式は、追加と廃止の手順を最初に決める。識別子は、一度使ったら意味を変えない。
- 出典: https://codeloopback.dev/articles/grpc-and-protobuf

### 19. 資源の名前としてのURI（Uniform Resource Identifier / RFC 3986）
- 内容: URIは、資源を識別する文字列の構文を定める。スキーム・権限・パス・クエリ・フラグメントへの分解に加え、正規化や相対参照の解決規則も含む。RFC 3986（2005年、STD 66）はRFC 2396などを置き換えた。
- 核心: 識別することと取得することを分け、多様な資源を共通の構文で指せるようにした。URIがあっても、取得できるとは限らない。失敗の型は、文字列の一致と資源の同一性を混同したり、部品ごとに解析や正規化が違ったりして、重複やアクセス制御の迂回を生むことである。
- 教え: 識別子を比べる前に、どこまで正規化するかを決め、システム全体で同じ規則を使う。
- 出典: https://www.rfc-editor.org/rfc/inline-errata/rfc3986.html

### 20. 状態を持たないHTTPに状態を足したCookie（HTTP State Management Mechanism / RFC 6265）
- 内容: Cookieは、サーバがブラウザに小さな状態を預け、次回から自動で送らせる仕組みである。セッションや設定の保持を可能にした一方、追跡の基盤にもなった。RFC 6265（2011年）は、実際に使われている挙動に合わせて仕様を整理し、RFC 2965を廃止した。
- 核心: ブラウザが自動で送る便利さは、意図しない要求にも認証情報が付く危うさと表裏である。失敗の型は、SecureやHttpOnly、後から導入されたSameSite（RFC 6265には含まれない）などの属性を適切に設定せず、漏洩やクロスサイトリクエストフォージェリ（CSRF）の入口を開けることである。
- 教え: 状態を預ける仕組みは、預け先・送付範囲・期限をセットで設計する。緩い既定値に頼らず、属性を明示する。
- 出典: https://www.rfc-editor.org/rfc/rfc6265.txt

### 21. 遠隔操作の標準形SSH（The Secure Shell Protocol / RFC 4251〜4254）
- 内容: SSHは、一本の暗号化された接続の上で、遠隔シェル・コマンド実行・ポート転送などを多重化して運ぶ。ホスト鍵によるサーバの確認と、公開鍵やパスワードによる利用者の認証を分けて持つ。中核の仕様は2006年のRFC 4251〜4254で、下記出典のRFC 4344は暗号化モードを追加する関連仕様である。
- 核心: 転送・利用者認証・接続の三層に分け、安全な接続を「土台」にして用途を重ねる。失敗の型は、初回接続時のホスト鍵の確認を流し読みし、なりすましへの防壁を運用で無効にすることである。
- 教え: 安全な土台を一本作り、用途はその上に重ねる。確認を省く運用は仕組みの強さを消すので、鍵の配布と確認も自動化の対象にする。
- 出典: https://www.rfc-editor.org/rfc/rfc4344.txt

### 22. 軽量な発行・購読MQTT（MQTT）
- 内容: MQTTは、ブローカーを介した発行・購読型の軽量プロトコルである。不安定な回線や小さな機器を前提に、三段階の配送保証（QoS 0〜2）と、異常切断を知らせる遺言メッセージ（Last Will）を持つ。1999年に考案され、現在はRFCではなくOASIS標準として管理されている。
- 核心: 切断を異常ではなく通常の出来事として設計し、保証の強さを用途ごとに選ばせた。失敗の型は、QoSがクライアントとブローカーの間の保証であることを見落とし、「最終の受信者が処理したはず」と考えて状態を進めることである。
- 教え: 保証は段階で選べるようにし、どの区間で何が保証されるかを明示する。切断は例外ではなく通常系に入れる。
- 出典: https://talira.ai/standards

### 23. ブラウザ同士をつなぐWebRTC（Web Real-Time Communication）
- 内容: WebRTCは、ブラウザ間で音声・映像・データを直接やり取りするための標準群で、NAT越え、暗号化、輻輳への適応を含む。APIはW3C、プロトコルはIETFが標準化し、2021年に主要な仕様が揃った。下記出典のRFC 8826は、そのセキュリティ上の考慮事項を扱う。
- 核心: メディアを直接運べても、接続前の情報交換（シグナリング）にはサーバなどの手段が要り、その方式は標準の範囲外である。経路は候補の収集と疎通確認（ICE）で選ぶ。失敗の型は、必ず直接つながる前提で作り、中継（TURN）が必要な環境で通信できなくなることである。
- 教え: 直接接続は速いが、つながらない場合の逃げ道まで含めて初めて製品になる。
- 出典: https://www.rfc-editor.org/info/rfc8826/

### 24. 要件レベルの言葉MUSTとSHOULD（Key words for use in RFCs to Indicate Requirement Levels / RFC 2119）
- 内容: RFC 2119（1997年、BCP 14）は、MUST・SHOULD・MAYなどの語の強さを定義し、「しなければならない」と「特別な理由がない限りそうすべき」を区別する。2017年のRFC 8174が、この特別な意味を持つのは大文字で書いた場合だけだと明確にした。
- 核心: 自然言語の曖昧さを、少数のキーワードの定義で抑えた。失敗の型は、SHOULDを「任意」と読み、外した場合の影響を検討しないまま、相互運用の場で初めて食い違いが表面化することである。
- 教え: 仕様では義務の強さを言葉で固定する。「原則として」と書くなら、外れてよい条件と影響も書く。
- 出典: https://datatracker.ietf.org/doc/rfc2119/

### 25. 頑健性の原則（Robustness Principle / RFC 1122）
- 内容: 「受信は寛容に、送信は厳密に」という原則で、Jon Postelが編集した1980年のTCP仕様（RFC 761）などに現れ、ポステルの法則とも呼ばれる。RFC 1122（1989年）は、これをインターネットホストの要件の中で改めて説き、予期しない入力や悪意ある入力への備えも求めた。
- 核心: 寛容な受信は接続性を上げる一方、逸脱した実装を固定化し、仕様の締め直しを難しくする。失敗の型は、寛容さが実装ごとの解釈差を生み、セキュリティ境界で悪用されることである。
- 教え: 寛容さは「壊れない」ことであって、「何でも推測して受け入れる」ことではない。境界では厳密に検証し、受け入れた逸脱は記録して解消の計画を持つ。
- 出典: https://rfc-explained.com/en/1122

### 26. 頑健なプロトコルの維持（Maintaining Robust Protocols / RFC 9413）
- 内容: RFC 9413（2023年）は、インターネットアーキテクチャ委員会（IAB）による情報提供の文書である。頑健性の原則を根拠に想定外の入力を許容し続けると、相互運用性と安全性がかえって損なわれると論じ、代わりにプロトコルを継続的に保守することを勧める。
- 核心: 逸脱を黙って受け入れると、誤りが事実上の仕様になり、新しい実装もそれをまねざるを得なくなる。失敗の型は、互換性対応を積み重ねた結果、仕様書だけを読んでも、実際に通信できる実装を作れなくなることである。
- 教え: 誤りは早く見えるようにし、相手の実装か仕様のどちらかを直す。例外対応を入れるなら、検出・期限・是正の手順とセットにする。
- 出典: https://www.rfc-editor.org/rfc/rfc9413.pdf

### 27. メール全体の地図（Internet Mail Architecture / RFC 5598）
- 内容: RFC 5598（2009年）は、メールを構成する役割（作成・提出・転送・配送・保管・閲覧）と、管理主体の境界を整理した情報提供の文書である。長年の運用で育った仕組みを、後から共通の用語と構造で描き直した。
- 核心: 役割と境界に共通の名前を与えたことで、認証やフィルタといった仕組みをどこに置き、誰が責任を持つかを議論しやすくした。失敗の型は、境界を曖昧にしたまま機能を足し、責任の所在が誰にも分からなくなることである。
- 教え: 大きな仕組みには、役割と境界の地図を用意する。最初に描けなかった場合でも、後から描く価値がある。
- 出典: https://www.rfc-editor.org/rfc/inline-errata/rfc5598.html

### 28. 標準の成熟度とSTD番号（Internet Standards / STD Index）
- 内容: RFCのすべてが標準ではなく、情報提供・実験的・BCPといった区分もある。標準化過程は、かつて提案標準・ドラフト標準・インターネット標準の三段階だったが、2011年のRFC 6410で提案標準とインターネット標準の二段階になった。STD番号はインターネット標準に与えられ、中身のRFCが改訂されても引き継がれる（TCPのSTD 7は現在RFC 9293を指す）。
- 核心: 「書かれた仕様」と「複数の実装と広い運用で確かめられた仕様」を区別する。ただし、TLS 1.3のように提案標準のまま広く使われるものも多く、区分だけでは普及度は測れない。失敗の型は、RFCという名前だけで標準と思い込むことや、変更され得るInternet-Draftに本番を賭けることである。
- 教え: 採用判断では、文書の区分に加え、実装の数と運用の実績、廃止・更新の関係を確かめる。
- 出典: https://www.rfc-editor.org/std-index/

### 29. ラフコンセンサスの作り方（On Consensus and Humming in the IETF / RFC 7282）
- 内容: RFC 7282（2014年）は、IETFが多数決ではなく「ラフコンセンサス」で物事を決める理由と方法を説明した情報提供の文書である。会場でのハミングは採決ではなく、議論の状況をつかむ手段だと位置づける。
- 核心: 問うべきは賛成の数ではなく、出された異論にきちんと向き合ったかである。全員の満足は要らないが、技術的な異論を人数で押し切ってはならない。失敗の型は、賛成多数を合意と取り違え、少数が指摘した欠陥を抱えたまま進むことである。
- 教え: 設計レビューでは「賛成か」より「受け入れられない理由があるか」を問う。退けた異論は、理由とともに記録する。
- 出典: https://datatracker.ietf.org/doc/html/rfc7282?ref=upstract.com

### 30. 成功するプロトコルの条件（What Makes for a Successful Protocol? / RFC 5218）
- 内容: RFC 5218（2008年）は、IABが過去のプロトコルの事例を比べ、普及の成否を分けた要因を整理した情報提供の文書である。当初の目的を果たして広く使われることを「成功」とし、想定した用途や規模を大きく超えた場合も区別して論じる。
- 核心: 初期の普及では、技術的な完成度よりも、導入者に見合う利益があることと、少しずつ導入できることが効く。失敗の型は、全員が同時に移行しないと利益が出ない設計にして、誰も最初の一歩を踏み出さないことである。
- 教え: 新しい仕組みは、最初の一人が単独で導入しても得をする形にする。想定を超えて広まった場合の規模と安全性も考えておく。
- 出典: https://ftp.nic.funet.fi/index/RFC/rfc5218.txt.pdf

### 31. 使わない拡張点は錆びつく（Long-Term Viability of Protocol Extension Mechanisms / RFC 9170）
- 内容: RFC 9170（2021年）は、仕様に拡張の余地を用意しても、実際に使われなければ、いざというとき機能しないことを事例とともに論じたIABの文書である。TLSでは、未知のバージョンを正しく扱えない実装が、新バージョンの展開を妨げた。
- 核心: 拡張点は、使い続けることでしか保てない。対策の一つに、予約した無意味な値を普段から混ぜ、未知の値を無視できない実装を早く見つける手法（GREASE、TLS向けはRFC 8701）がある。失敗の型は、「将来のため」の拡張点を試さずに放置し、必要になった時点で使えないと知ることである。
- 教え: 拡張点や切り替え機構は、普段から動かして確かめる。使う予定も試す手段もない拡張点は、あるものとして数えない。
- 出典: https://www.rfc-editor.org/info/rfc9170/

## 4. デザインパターン集

### 1. 生成を委ねるFactory Method（Factory Method）
- 内容: 生成用のメソッドを抽象として定め、どの具象クラスを作るかをサブクラスに委ねる。利用側は抽象的な型だけを知る。Gamma、Helm、Johnson、Vlissidesの4人（通称GoF）による『Design Patterns』（1994年）の生成パターンの一つである。
- 核心: 「何を作るか」の判断を利用箇所から切り離す。失敗の型は、生成の分岐が利用箇所ごとに散らばり、種類を増やすたびに全箇所を直す羽目になることである。
- 教え: 生成は判断である。判断は一箇所に集め、利用側には結果だけを渡す。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 2. 段階的に組み立てるBuilder（Builder）
- 内容: 複雑なオブジェクトの構築手順と表現を分離し、同じ手順から異なる完成形を作れるようにするGoFの生成パターンである。必須項目と任意項目が多い生成を読みやすくする用法は、Joshua Blochの『Effective Java』で広まった派生形で、GoFの原義とは狙いが少し異なる。
- 核心: 構築途中の不完全な状態を外部に見せず、完成時に一括で検証する。失敗の型は、引数の多いコンストラクタに同じ型の値を並べ、順序の取り違えを型で防げなくなることである。
- 教え: 不完全な中間状態を公開しない。組み立てと検証を一つの入口に閉じる。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 3. 形を変換するAdapter（Adapter）
- 内容: 既存のインターフェースを、利用側が期待する形へ変換する薄い層である。外部ライブラリや旧システムを、内部の言葉に翻訳して取り込むときに使う。
- 核心: 外部の都合を境界で吸収し、内部へ漏らさない。失敗の型は、変換層を作らず外部の型を内部全体に引き回し、差し替えが全面改修になることである。
- 教え: 外部との接触面には翻訳層を置く。内部の言葉を守ることが、差し替え可能性を守る。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 4. 包んで機能を足すDecorator（Decorator）
- 内容: 同じインターフェースを持つ包みを重ねて、ログ・キャッシュ・再試行といった付加機能を組み合わせる。継承で種類を増やす代わりに、合成で組み合わせを表現する。
- 核心: 機能の組み合わせを、クラスの種類ではなく重ね方で表す。失敗の型は、継承による組み合わせ爆発か、逆に包みが深くなりすぎて実行順序と障害箇所が見えなくなることである。
- 教え: 直交する機能は継承ではなく合成で重ねる。重ねる順序が意味を持つ場合は、その順序を明示する。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 5. 入口を一本化するFacade（Facade）
- 内容: 複雑なサブシステムに対して、よく使う操作を束ねた単純な入口を提供する。利用側は内部の部品構成を知らずに済む。GoFの原義では、必要な利用者が内部の部品を直接使うことまでは禁じていない。
- 核心: 選択肢を減らすこと自体が価値であり、内部の自由度を利用側に背負わせない。失敗の型は、入口が内部の全機能を素通しするだけの巨大な中継になり、単純化の意味を失うことである。
- 教え: 良い入口は、できることを絞ることで使い方を教える。全機能をそのまま並べた入口は、設計の放棄に近い。
- 出典: https://www.hillside.net/elements-of-reusable-object-oriented-software-book

### 6. 代理を立てるProxy（Proxy）
- 内容: 実物の代わりに立つ代理が、遅延生成・アクセス制御・遠隔呼び出し・キャッシュなどを担う。利用側は実物と同じインターフェースで扱える。
- 核心: 「いつ、どのように実物に触るか」を代理が制御する。失敗の型は、遠隔の代理をローカルと同等に見せ、遅延と失敗が利用側の想定を裏切ることである。
- 教え: 代理は便利だが、実物との距離（遅延・失敗）まで隠すと事故になる。隠す範囲を選ぶ。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 7. 変化を通知するObserver（Observer）
- 内容: 状態を持つ側が、変化のたびに登録された購読者へ通知する。表示や派生処理を、本体のロジックから切り離して後付けできる。
- 核心: 本体は購読者を抽象的な通知先としてだけ扱い、具体的な型を知らない。失敗の型は、通知の連鎖が循環したり順序依存を生んだりして、変化の出所を追えなくなることである。
- 教え: 通知は結合を弱めるが、流れの追跡は難しくなる。通知の連鎖には上限と記録を持たせる。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 8. アルゴリズムを差し替えるStrategy（Strategy）
- 内容: 処理の手順そのものを部品として切り出し、差し替え可能にする。条件分岐の山を、名前のある手順の集合へ置き換える形である。
- 核心: 「何をするか」と「どうするか」を分け、増えるのを手順の種類だけにする。失敗の型は、要件が増えるたびに巨大な条件文へ枝を足し、テストの組み合わせが爆発することである。
- 教え: 増え続ける分岐は、名前のある部品へ昇格させる。分岐の追加が既存部品の改修にならない形を目指す。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 9. 状態を型にするState（State）
- 内容: オブジェクトの振る舞いを状態ごとの部品に分け、現在の状態に応じて切り替える。状態フラグと条件分岐の組み合わせを、状態の集合と遷移へ置き換える。
- 核心: 状態と遷移に名前を与え、あり得ない組み合わせが紛れ込む余地を減らす。失敗の型は、真偽値の組み合わせで状態を表し、存在しないはずの組み合わせが本番で現れることである。
- 教え: 状態は列挙し、遷移は表にする。言語の型で表せるなら、あり得ない組み合わせを書けない形にするのが一番強い。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 10. 要求をオブジェクトにするCommand（Command）
- 内容: 実行したい操作を引数ごとオブジェクトとして包み、キュー・履歴・取り消し・再実行の対象にする。操作の発行と実行を時間的に切り離せる。
- 核心: 操作を「値」として扱い、記録・再送・取り消しを同じ形で行う。失敗の型は、再実行を想定しない副作用を操作に含め、再送のたびに二重に効いてしまうことである。
- 教え: 操作を値にすると、履歴と再実行が設計できる。再実行に耐えるか（冪等か）を必ず問う。
- 出典: https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software

### 11. 手続きの集まりとしてのTransaction Script（Transaction Script）
- 内容: 業務処理を、要求ごとに一本の手続きとして書く素朴な形である。Martin Fowlerの『Patterns of Enterprise Application Architecture』（2002年、以下PoEAA）に収録された。規則が少なく単純な領域では、理解しやすく実装も速い。
- 核心: 複雑さに見合った構造だけを持つ。失敗の型は、規則が増えた後も手続きの複製で凌ぎ、同じ規則が何箇所にも散ることである。
- 教え: 構造は複雑さへの支払いである。複雑さが来る前に払いすぎない、来たら払い惜しまない。
- 出典: https://www.martinfowler.com/eaaCatalog/

### 12. 業務の言葉で組むDomain Model（Domain Model）
- 内容: 業務の概念と規則を、データと振る舞いを併せ持つオブジェクトの網として表すPoEAAのパターンである。規則が複雑で相互に絡む領域に向く。
- 核心: 規則の置き場所を、概念そのものに寄せる。失敗の型は、データだけの入れ物とそれを操作する手続き群に分離し、規則が再び散らばることである。Fowlerはこれを「ドメインモデル貧血症（Anemic Domain Model）」と呼んで批判した。
- 教え: 規則は、関係する概念のそばに置く。複雑な領域でデータと振る舞いを分けると、規則の散逸を招く。
- 出典: https://www.martinfowler.com/eaaCatalog/

### 13. 境界を定めるService Layer（Service Layer）
- 内容: アプリケーションが提供する操作を層として定め、トランザクションの制御や応答の調整をそこに集める。画面や外部APIは、この層を通して業務に触れる。PoEAAに収録され、執筆はRandy Staffordによる。
- 核心: 「一つの操作」の境界を一箇所で定義する。失敗の型は、入口ごとにトランザクションや権限の扱いがばらつき、経路によって結果が変わることである。
- 教え: 操作の境界は一箇所で決める。入口が増えても、境界の規則は増やさない。
- 出典: https://www.martinfowler.com/eaaCatalog/

### 14. 永続化を翻訳するData Mapper（Data Mapper）
- 内容: ドメインのオブジェクトとデータベースの行の対応付けを、専用の翻訳層が担うPoEAAのパターンである。オブジェクトとデータベースは互いを知らず、対応関係を知るのは翻訳層だけである。
- 核心: 業務の形と保存の形は変化の理由が違うため、分けておく。失敗の型は、テーブルの形がそのまま画面と業務に漏れ、スキーマ変更が全面に波及することである。
- 教え: 変化の理由が違うものは分ける。保存形式は業務の言葉ではない。
- 出典: https://www.martinfowler.com/eaaCatalog/

### 15. 変更を束ねるUnit of Work（Unit of Work）
- 内容: 一連の操作で生じた新規・変更・削除を記録し、最後にまとめて書き込むPoEAAのパターンである。書き込みの順序と並行更新の問題を一箇所で扱い、データベースのトランザクションと組み合わせて中途半端な状態を防ぐ。
- 核心: 「いつ書くか」を、操作のたびではなく境界で決める。失敗の型は、都度書き込みで順序依存と部分失敗を抱え、整合性の回復が手作業になることである。
- 教え: 書き込みは境界でまとめる。部分的に書かれた状態を、誰がどう戻すかを先に決める。
- 出典: https://www.martinfowler.com/eaaCatalog/

### 16. 一対多の配信Publish-Subscribe（Publish-Subscribe Channel）
- 内容: 発行者がチャネルへ送り、購読者がそれぞれ複製を受け取る。Gregor HohpeとBobby Woolfの『Enterprise Integration Patterns』（2003年、以下EIP）に収録された統合パターンである。発行者は受け手の数も種類も知らない。
- 核心: 送り手と受け手の結合を、チャネルとメッセージの形式だけに絞る。失敗の型は、購読者が増えるほど全体の流れが見えなくなり、誰が何を受けて何をしたか追えなくなることである。
- 教え: 結合を切るほど、流れの観測に投資が要る。配信の記録なしに購読者を増やさない。
- 出典: https://camel-docs-i18n.github.io/enterprise-integration-patterns.html

### 17. 内容で振り分けるContent-Based Router（Content-Based Router）
- 内容: メッセージの中身を見て送り先を切り替えるEIPのパターンである。振り分け規則を送信側から切り離し、経路の変更を一箇所で行える。
- 核心: 経路の判断を、送り手でも受け手でもない場所に集める。失敗の型は、振り分け規則が各所に散り、条件の重なりや漏れでメッセージが迷子になることである。
- 教え: 判断は一箇所に集め、どの規則にも当たらない場合の行き先を必ず決める。
- 出典: https://camel-docs-i18n.github.io/enterprise-integration-patterns.html

### 18. 失敗の置き場所Dead Letter Channel（Dead Letter Channel）
- 内容: 配送できない、または配送すべきでないと判断されたメッセージを、メッセージング基盤が専用の置き場所へ移すEIPのパターンである。EIPは、届いたが受け手が解釈できないものを送る先をInvalid Message Channelとして区別する。現在の実務では、処理の再試行が上限に達したものも含めて「デッドレターキュー」と呼ぶことが多い。
- 核心: 失敗を「消える」ものから「滞留して見える」ものに変える。失敗の型は、再試行の果てに黙って捨て、利用者の指摘で初めて欠落に気づくことである。
- 教え: 失敗には置き場所と、そこを見る運用を用意する。黙って捨てる設計は、欠落を隠す設計である。
- 出典: https://camel-docs-i18n.github.io/enterprise-integration-patterns.html

### 19. 重複を吸収するIdempotent Receiver（Idempotent Receiver）
- 内容: 同じメッセージが二度届いても結果が一度分になるよう、受け手を作るEIPのパターンである。識別子で重複を検出して捨てる方法と、何度適用しても結果が同じになる操作として設計する方法がある。
- 核心: 「ちょうど一度」の配送に頼らず、受け手が重複に耐える形へ問題を移す。失敗の型は、重複が来ない前提で加算や発行を行い、再送のたびに二重に効くことである。
- 教え: 再送がある世界では、重複は通常の出来事である。配送の保証に期待するより、受け手を冪等にする。
- 出典: https://camel-docs-i18n.github.io/enterprise-integration-patterns.html

### 20. 取り合って処理を分担するCompeting Consumers（Competing Consumers）
- 内容: 同じキューを複数の処理者が取り合い、処理能力を横に増やすEIPのパターンである。一件のメッセージは、原則としてどれか一つの処理者に渡る。ただし再送があれば、別の処理者へ重複して届くことがある。
- 核心: 全体の処理順序の保証を手放す代わりに、処理量の伸縮を得る。失敗の型は、順序に依存する処理をこの形に乗せ、並行処理で前後が入れ替わって壊れることである。
- 教え: 並行化の前に、順序依存の有無を確認する。順序が要るなら、キーごとに分割するなどして順序を守る範囲を狭める。
- 出典: https://programming.tamnd.com/enterprise-integration-patterns/

### 21. 長い取引を補償でつなぐSaga（Saga Pattern）
- 内容: 長い取引を、小さな局所取引の連鎖と、失敗時の補償操作で構成する。Hector Garcia-MolinaとKenneth Salemの論文「Sagas」（1987年、ACM SIGMOD）が、データベースの長時間トランザクション向けに提案した。後に、複数のサービスにまたがる整合性の取り方として広く応用された。
- 核心: 全体の原子性を諦め、途中の状態が他から見えることを受け入れた上で、戻し方を設計する。失敗の型は、補償できない操作（送信済みの通知など）を連鎖の途中に入れ、戻せない中途半端を残すことである。
- 教え: 分散した整合性は、進め方と同じだけ戻し方で決まる。補償できない操作は、できるだけ連鎖の後ろに置く。
- 出典: https://microservices.io/patterns/microservices.html

### 22. 書き込みと発行を原子化するTransactional Outbox（Transactional Outbox）
- 内容: 業務データの更新と、発行したいイベントの記録を同一トランザクションで書き、別工程が記録を読み取って発行する。データベースとメッセージ基盤への二重書き込みで、片方だけが成功する事故を防ぐ。
- 核心: 「書く」と「知らせると決める」を、同じ原子性の内側に置く。失敗の型は、更新後に発行が失敗し、知らせるべき変化が永遠に知らされないことである。
- 教え: 二つの書き込み先に原子性が要るなら、片方を記録として同じ場所に書き、発行は後工程に任せる。後工程は同じイベントを二度発行し得るので、受け手の冪等性と組にする。
- 出典: https://microservices.io/patterns/microservices.html

### 23. 入口を集約するAPI Gateway（API Gateway）
- 内容: 外部からの要求を一つの入口で受け、認証・流量制限・振り分け・集約を行ってから内部のサービスへ渡す。利用者の種類ごとに入口を分ける変種は、Backends for Frontendsと呼ばれる。
- 核心: 外部向けの都合と内部の構成を切り離す。失敗の型は、入口に業務ロジックが溜まり、すべての変更がそこを通る開発の渋滞点と、止まれば全体が止まる単一障害点を兼ねることである。
- 教え: 入口は翻訳と交通整理に徹する。業務の判断を入口に置くと、結合がそこへ集中する。
- 出典: https://microservices.io/patterns/microservices.html

### 24. 障害を遮断するCircuit Breaker（Circuit Breaker）
- 内容: 失敗が続く相手への呼び出しを一時的に遮断して即座に失敗を返し、時間をおいて試験的に呼び出しを再開する。Michael Nygardの『Release It!』（初版2007年、第2版2018年）が安定性パターンの一つとして広めた。
- 核心: 待つこと自体が資源を食い、障害を伝播させる。失敗の型は、タイムアウトなしに待ち続け、スレッドや接続が枯渇して自らも倒れる連鎖である。
- 教え: 失敗は速く返す。待つ時間には必ず上限を付け、相手の回復を試す手順を持つ。
- 出典: https://synchronium.github.io/software-architecture-wiki/concepts/stability-patterns.html

### 25. 区画で沈没を防ぐBulkhead（Bulkhead Pattern）
- 内容: 資源（スレッド、接続、キューなど）を用途ごとに区画分けし、一つの区画の枯渇が全体へ広がらないようにする。船の隔壁になぞらえた名前で、これも『Release It!』の安定性パターンに含まれる。
- 核心: 共有資源の取り合いは障害の伝播経路になるため、あらかじめ分けておく。失敗の型は、全機能が同じプールを共有し、重要でない処理の暴走が重要機能を道連れにすることである。
- 教え: 重要度が違う処理は、資源も分ける。共有は効率を得る代わりに、障害の伝播経路も抱え込む。
- 出典: https://learn.microsoft.com/da-dk/azure/well-architected/reliability/design-patterns

### 26. 読み取りを速くするCache-Aside（Cache-Aside Pattern）
- 内容: アプリケーションがまずキャッシュを見て、なければ本元から読んでキャッシュへ入れる。書き込み時は本元を更新してからキャッシュの該当項目を無効化し、残る古さは有効期限で抑える。
- 核心: キャッシュの管理責任をアプリケーション側に置き、本元を単純に保つ。失敗の型は、無効化の漏れで古い値が残り続けることと、期限切れの瞬間に本元へ要求が殺到することである。
- 教え: キャッシュは古さとの取引である。期限と無効化と、切れた瞬間の殺到対策をセットで設計する。
- 出典: https://www.stuartrobertson.online/articles/software-architecture/system-design-patterns/

### 27. 段階的に置き換えるStrangler Fig（Strangler Fig Pattern）
- 内容: 旧システムの前に振り分けの入口を置き、機能ごとに新実装へ移していく移行パターンである。Martin Fowlerが2004年に、宿主の木を覆いながら育ち、やがて取って代わる絞め殺しイチジクになぞらえて紹介した。
- 核心: 移行を一つの大きな賭けから、戻せる小さな移行の列に変える。失敗の型は、振り分けの層が恒常化し、新旧両方を保守し続ける状態に陥ることである。
- 教え: 置き換えは段階に分け、各段階で戻れる形にする。移行の足場には撤去の期限を付ける。
- 出典: https://www.bobbyencoded.com/blog/2026/11/01/pattern-map-cloud-structure

### 28. 脇に添えるSidecar（Sidecar Pattern）
- 内容: 本体の脇に、ログ収集・通信制御・設定配布などを担う補助プロセスや補助コンテナを添える。本体にほとんど手を入れずに、運用機能を横断的に足せる。Brendan BurnsとDavid Oppenheimerの論文「Design Patterns for Container-based Distributed Systems」（2016年、USENIX HotCloud）が、コンテナの設計パターンとして整理した。
- 核心: 業務の本体と運用の付加機能を、プロセスやコンテナの境界で分ける。失敗の型は、脇役が増えるほど資源消費と障害箇所が増え、本体より脇役の管理が重くなることである。
- 教え: 横断機能は本体の外へ出す。ただし付随物の数と資源は、全体のコストとして数える。
- 出典: https://learn.microsoft.com/en-us/azure/well-architected/performance-efficiency/design-patterns

### 29. 言葉の境界Bounded Context（Bounded Context）
- 内容: 同じ言葉が文脈ごとに違う意味を持つことを認め、一つのモデルが一貫して通用する範囲を境界として引く。Eric Evansの『Domain-Driven Design』（2003年）が示した戦略的設計の中心概念である。境界の間の関係と翻訳は明示する。
- 核心: 全社で一つの統一モデルを目指すことの難しさを認め、意味の範囲を区切る。失敗の型は、文脈の違う概念を同名で共有し、変更のたびに無関係な領域まで壊れることである。
- 教え: 言葉の意味が変わる場所に境界を引く。境界を越えるデータには翻訳を置く。
- 出典: https://cloudparts.dev/concepts/ddd/

### 30. 整合性の単位Aggregate（Aggregate）
- 内容: 一緒に整合性を保つべきオブジェクトの集まりを一つの単位とし、外部からは代表（ルート）を通してだけ触れる。Evansの『Domain-Driven Design』が示した戦術的設計の要素で、一つのトランザクションで更新する範囲の目安になる。
- 核心: 強い整合性の範囲を明示し、その外側とは結果整合でつなぐ。失敗の型は、単位を大きくしすぎて競合とロックで詰まるか、小さくしすぎて守るべき規則が単位の外へ漏れることである。
- 教え: 単位の大きさは、同時に守るべき規則で決め、競合の頻度で見直す。範囲の外は遅れて揃う形にする。
- 出典: https://vault.nvz011.dev/system-design/glossary/domain-driven-design/

### 31. 読みと書きを分けるCQRSとEvent Sourcing（CQRS / Event Sourcing）
- 内容: CQRSは更新用と参照用のモデルを分ける形で、Bertrand Meyerのコマンド・クエリ分離の原則を発展させ、Greg Youngらが広めた。Event Sourcingは、現在の状態ではなく起きた出来事の列を正として保存する。併用されることが多いが、互いに独立した選択であり、片方だけでも採用できる。
- 核心: CQRSは読みと書きで適した形が違うことを認め、Event Sourcingは現在の状態を出来事の畳み込み結果と捉え直す。失敗の型は、必要のない場面で導入し、参照側の反映遅れ、イベント形式の変更対応、再構築の運用負担だけを引き受けることである。
- 教え: CQRSは読みと書きの要求が大きく食い違う場合に、Event Sourcingは履歴そのものが価値を持つ場合に選ぶ。分離のための分離は、複雑さの支払いだけが残る。
- 出典: https://bewiseapps.com/software-architecture-wise/data-architecture/cqrs-and-event-sourcing

### 32. 中核を守るHexagonal Architecture（Hexagonal Architecture / Ports and Adapters）
- 内容: 業務の中核を中心に置き、外部との対話をポート（中核が定める出入口の取り決め）とアダプタ（具体的な技術との接続）に分ける。画面・データベース・外部API・テストは、差し替え可能な周辺として同列に扱う。Alistair Cockburnが2005年に公開した文書で知られる。六角形の「六」に特別な意味はない。
- 核心: 依存の向きを外から内へ統一し、中核が外部の都合を知らない形にする。失敗の型は、層を増やすこと自体が目的化し、単純な処理まで何重もの受け渡しになることである。
- 教え: 守るのは「中核は外部を知らない」という向きである。ポートの数は、守るべき境界の数に合わせる。
- 出典: https://engineering-atlas.hogivano.dev/l/sd/hexagonal-architecture/


### 33. 構造が崩れる力学Big Ball of Mud（Big Ball of Mud）
- 内容: Brian FooteとJoseph Yoderが1997年のパターン会議PLoPで発表した論文である。場当たり的に育ち、明確な構造を失ったシステムを「大きな泥だんご」と名付け、それがなぜ広く見られるのかを論じた。
- 核心: 泥だんごを単なる怠慢とせず、時間・費用・経験の不足や変わり続ける要求といった現実の力の結果として捉える。失敗の型は、使い捨てのつもりのコードが本番に残り、継ぎ足しを重ねて誰も全体を説明できなくなることである。
- 教え: 構造は放置すれば崩れる。崩す力を前提に、継続的な手入れの時間を計画へ組み込む。
- 出典: https://www.academia.edu/71493615/Big_Ball_of_Mud

## 5. 技術書の古典・有名エンジニアリングブログ・講演

### 1. 人月の神話（The Mythical Man-Month）
- 内容: フレデリック・ブルックスが、IBMのOS/360開発を率いた経験をもとに1975年に刊行した古典である（増訂版は1995年）。人と月は交換可能だという前提を崩し、遅れた計画への増員はさらに遅れを招くこと、概念の完全性が設計の要であることを示した。
- 核心: 分割できない作業と、人数とともに増える調整コストが、人数と期間の単純な反比例を破る。失敗の型は、遅延への対処として増員を選び、教育と調整で既存の戦力をさらに削ることである。
- 教え: 人月は交換可能な通貨ではない。遅れたら、まず範囲と順序で調整し、増員は最後の手段にする。
- 出典: https://www.geschichte-der-informatik.de/articles/fred_brooks_and_the_mythical_man-month/

### 2. 銀の弾丸はない（No Silver Bullet）
- 内容: ブルックスが1986年に発表し、翌年IEEE Computer誌に再掲された論文である。ソフトウェアの難しさを本質的なものと偶有的なものに分け、生産性・信頼性・単純さを単独で10年以内に一桁改善する技術や管理手法は見当たらないと論じた。
- 核心: 道具の進歩が消せるのは偶有的な難しさだけで、仕様・設計・概念構造の難しさは残る。失敗の型は、新しい道具や手法に本質的な難しさの解決を期待し、概念設計を疎かにすることである。
- 教え: 改善策は、本質と偶有のどちらに効くかで評価する。本質的な難しさには、既製品の利用、試作による要求の明確化、段階的な開発、優れた設計者の育成で臨む。
- 出典: https://courses.cs.duke.edu/compsci408/fall25/readings/no_silver_bullet.pdf

### 3. 達人プログラマー（The Pragmatic Programmer）
- 内容: アンドリュー・ハントとデビッド・トーマスによる1999年の書籍である（20周年記念版は2019年）。直交性、DRY、割れた窓、曳光弾による開発、知識への投資など、実務者の作法を特定の言語に依存しない短い原則として示した。
- 核心: 小さな判断の積み重ねが、システム全体の変えやすさを決める。失敗の型は、重複、密結合、放置された警告といった目先の近道を積み、変更コストを静かに膨らませることである。
- 教え: 原則は暗記するものではなく、判断の場面で引くものである。割れた窓は、見つけたときに直すか、少なくとも記録する。
- 出典: https://books.google.com/books/about/The_Pragmatic_Programmer.html?id=LhOlDwAAQBAJ

### 4. SRE本（Site Reliability Engineering）
- 内容: Googleの実践をまとめた2016年の書籍である（ベッツィ・ベイヤーほか編）。運用をソフトウェア工学の問題として扱い、サービスレベル目標（SLO）、エラーバジェット、トイルの削減、非難なきポストモーテムを体系的に解説した。
- 核心: 信頼性は100%を目指すものではなく、許容できる失敗の量を決めて開発速度と釣り合わせるものである。失敗の型は、目標値のない「止めるな」という要求で、運用が手作業と疲弊に沈むことである。
- 教え: 信頼性には目標値と予算を持たせる。繰り返しの手作業は、量を測って自動化の対象にする。
- 出典: https://searchworks.stanford.edu/view/13463707

### 5. データ指向アプリケーションデザイン（Designing Data-Intensive Applications）
- 内容: マーティン・クレップマンによる2017年の書籍である。レプリケーション、パーティショニング、トランザクション、分散合意、ストリーム処理を、個々の製品の使い方ではなく原理から解説した。
- 核心: 各方式の保証と代償を、障害時の振る舞いまで含めて比較する。失敗の型は、製品の宣伝文句で方式を選び、自分の障害条件に合わない保証に頼ることである。
- 教え: データ基盤は、平常時の速さだけでなく障害時の振る舞いで選ぶ。「一貫性」などの保証の言葉は、定義まで遡って読む。
- 出典: https://mitpressbookstore.mit.edu/book/9781449373320

### 6. 書き直しは最悪の戦略（Things You Should Never Do, Part I）
- 内容: ジョエル・スポルスキーが2000年に公開したエッセイである。Netscapeの全面書き直しを例に、既存コードを捨てて一から作り直す判断を、ソフトウェア企業が犯しうる最悪の戦略的誤りだと批判した。
- 核心: 古いコードの見苦しさの一部は、過去の不具合や例外への対処が蓄積したものである。失敗の型は、読みにくさを理由に書き直し、埋まっていた知見を失って同じ不具合を再演し、その間の市場での時間も失うことである。
- 教え: 書き直しの前に、既存コードが何を守っているかを棚卸しする。改善や置き換えは段階的に行う。
- 出典: https://www.readpipe.org/posts/a3d6a096-df3f-4022-9b9c-08b25e3e3be2

### 7. リファクタリング（Refactoring）
- 内容: マーティン・ファウラーによる1999年の書籍である（第2版は2018年）。外部から見た振る舞いを変えずに内部構造を改善する手順を、名前の付いたカタログとして整理し、小さな変換とテストを組み合わせる進め方を広めた。
- 核心: 改善を「勇気」の問題から「手順」の問題に変えた。失敗の型は、テストのない状態で大きく書き換え、振る舞いの変更と構造の変更を混ぜて、不具合の原因を切り分けられなくすることである。
- 教え: 構造の変更と振る舞いの変更は分ける。安全網のない改善は、改善ではなく賭けである。
- 出典: https://www.martinfowler.com/books/refactoring.html

### 8. クリーンコード（Clean Code）
- 内容: ロバート・C・マーティンによる2008年の書籍である。命名、関数の大きさ、コメント、整形など、読みやすいコードの作法を具体例で示した。コードは書く時間より読む時間の方がはるかに長いという前提に立つ。
- 核心: 読み手のコストを、コードを書く際の判断の中心に置いた。失敗の型は、作法を教条として機械的に適用し、文脈に合わない細分化や過剰な抽象化を生むことである。
- 教え: 作法は読み手のための道具であり、目的ではない。適用の前に、誰がどう読むかを考える。
- 出典: https://www.mycplus.com/resources/books/best-software-engineering-books/

### 9. 計算機プログラムの構造と解釈（Structure and Interpretation of Computer Programs）
- 内容: ハロルド・エイブルソンとジェラルド・ジェイ・サスマンがジュリー・サスマンとともに著した、1985年刊行の教科書である（第2版は1996年）。手続きとデータの抽象化、状態と代入、メタ言語的抽象までを、Lispの方言Schemeで通して教える。
- 核心: 複雑さに対処する力の中心は、抽象化の階層を自分で組み立てる力にある。失敗の型は、道具の使い方だけを覚え、概念を組み立てる訓練を欠いたまま大きな問題に当たることである。
- 教え: 言語や道具は替わるが、抽象化の作り方は残る。必要なら、問題に合った言語を自分で作るという選択肢も持つ。
- 出典: https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/6515/sicp.zip/sicp.html

### 10. ソフトウェア設計の哲学（A Philosophy of Software Design）
- 内容: ジョン・オースターハウトによる2018年の書籍である（第2版は2021年）。設計の中心課題を複雑さの低減と捉え、深いモジュール、情報隠蔽、汎用と特殊の切り分けなどを論じた。
- 核心: 良い部品とは、単純なインターフェースの裏に多くの機能と複雑さを隠す「深い」ものである。失敗の型は、小さく分けること自体を善とし、浅い部品を増やして全体を複雑にすることである。
- 教え: 分割の前に、何を隠せるかを問う。部品は、インターフェースの単純さと、その裏で引き受ける機能の大きさの比で評価する。
- 出典: https://next.laranevans.com/topics/software-design/a-philosophy-of-software-design/

### 11. 大規模組織のソフトウェア工学（Software Engineering at Google）
- 内容: タイタス・ウィンターズ、トム・マンシュレック、ハイラム・ライトの編纂による2020年の書籍である。ソフトウェア工学を「時間で積分したプログラミング」と捉え、時間・規模・トレードオフの観点から、テスト、レビュー、廃止などの実践を整理した。
- 核心: コードは、長期間、大人数で維持される前提で判断すべきである。失敗の型は、短期の速さのために、将来の全員が払う保守コストを先送りすることである。
- 教え: 判断は「今の速さ」だけでなく、時間と人数を掛けた総コストで評価する。廃止の手順も設計に含める。
- 出典: https://www.halmurattahir.com/books/software-engineering-at-google

### 12. まずモノリスから（Monolith First）
- 内容: マーティン・ファウラーが2015年に公開した記事である。マイクロサービスの成功例の多くは大きくなったモノリスの分割から始まっているという観察から、新規の開発はまず一体型で始めるべきだと論じた。ファウラー自身、事例はまだ少なく、結論は暫定的だと断っている。
- 核心: 分割の成否は境界の正しさに左右されるが、適切な境界を最初から見抜くのは難しい。失敗の型は、流行に乗って早期に分割し、誤った境界の上に分散の複雑さを積むことである。
- 教え: 境界が見えるまでは、変えやすい一体型で学ぶ。ただし、後で分割できるよう、内部のモジュール境界は初期から意識する。
- 出典: https://pepla.co.za/blog/microservices-vs-monoliths-2026.html

### 13. タイムアウト・再試行・ジッター（Timeouts, Retries and Backoff with Jitter）
- 内容: マーク・ブルッカーがAmazon Builders' Libraryで公開した実践記事である。分散システムにおけるタイムアウトの決め方、再試行の制限、指数バックオフとランダムな揺らぎ（ジッター）の必要性を解説した。
- 核心: 再試行は一時的な失敗には有効だが、過負荷が原因の失敗では負荷を増やして障害を長引かせる。失敗の型は、多数のクライアントが同時に再試行したり、複数の層がそれぞれ再試行したりして、回復しかけた相手を再び倒すことである。
- 教え: 再試行には上限、間隔、揺らぎを付け、再試行しても安全な（冪等な）操作に限る。失敗時の振る舞いは、平常時と同じ重さで設計する。
- 出典: https://lumigo.io/blog/amazon-builders-library-in-focus-1-timeouts-retries-and-backoff-with-jitter/

### 14. 本番で壊して学ぶカオスエンジニアリング（Chaos Engineering）
- 内容: システムに意図的に障害を注入し、想定通り耐えるかを検証する実践である。2010年代初頭に、サーバーを無作為に停止させるNetflixのChaos Monkeyで広く知られ、のちに定常状態の仮説を立てて実験する手法として原則が整理された。
- 核心: 耐障害性は設計図だけでは確かめられず、実験による裏付けが要る。失敗の型は、障害対策を机上で信じ込み、実際に倒れる経路を本番の事故で初めて知ることである。
- 教え: 対策は実験で確かめる。影響範囲を絞り、すぐ中止できる手段を用意したうえで、小さく壊して学ぶ。
- 出典: https://launchdarkly.com/blog/testing-in-production-the-netflix-way/

### 15. 簡単さと易しさは違う（Simple Made Easy）
- 内容: Clojureの作者リッチ・ヒッキーによる2011年の講演である。絡み合っていないことを指す「単純（simple）」と、手近で馴染みがあることを指す「易しい（easy）」を区別し、両者の混同を戒めた。
- 核心: 複雑さの正体は、部品の数ではなく部品同士の絡み合いである。失敗の型は、書き始めの易しさで道具を選び、絡み合いが増えた後で変更が進まなくなることである。
- 教え: 選定では「今の易しさ」と「絡み合いの少なさ」を分けて評価する。長期の変えやすさに効くのは後者である。
- 出典: https://www.bencode.io/posts/hackertalks/

### 16. ハンモック駆動開発（Hammock Driven Development）
- 内容: リッチ・ヒッキーによる2010年の講演である。難しい問題は、まず問題を正確に述べ、制約や既知の解を集中して調べたうえで、コンピューターから離れて考え、睡眠を含む背景の思考にも委ねるべきだと説いた。
- 核心: 解法の質は問題の理解の質に左右され、理解には距離と時間が要る。失敗の型は、理解の浅いまま実装を始め、間違った問題を速く解いてしまうことである。
- 教え: 難しい設計は、書く前に離れて考える。その前に、問題、制約、分かっていないことを書き出しておく。
- 出典: https://tinybrain.fans/hammock-driven-development.html

### 17. goto文有害論（Go To Statement Considered Harmful）
- 内容: エドガー・ダイクストラが1968年にCommunications of the ACM誌に寄せた書簡である。無制限のgoto文が、静的なプログラム文と動的な実行過程の対応を壊し、理解を困難にすると論じ、構造化プログラミングをめぐる議論を広げた。題名は編集側が付けたものとされる。
- 核心: 人は、時間とともに進む過程を思い描くのが比較的苦手なので、文面の構造と実行の進み方の隔たりを小さくすべきである。失敗の型は、制御の流れが文面から読み取れず、変更の影響範囲を誰も言えなくなることである。
- 教え: 読む順序と実行される順序をできるだけ対応させる。追えない制御の流れは、それ自体を設計上の問題として扱う。
- 出典: https://cacm.acm.org/opinion/forum-5/

### 18. 伽藍とバザール（The Cathedral and the Bazaar）
- 内容: エリック・S・レイモンドが1997年に発表したエッセイである。リリースまで少人数で作り込む「伽藍」方式と、早期かつ頻繁に公開して多数の参加を得る「バザール」方式を、Linuxと自身のfetchmail開発の経験から対比し、「十分な目があれば、どんなバグも深刻ではない」という経験則を示した。
- 核心: 早期の公開と利用者の参加が、欠陥の発見と修正を速める。失敗の型は、完成まで隠すことで誤った前提への投資を続け、軌道修正の機会を失うことである。
- 教え: 早く出して、早く間違いを知る。ただし、公開するだけで目が集まるわけではなく、参加しやすさと応答の速さも要る。
- 出典: https://firstmonday.org/ojs/index.php/fm/article/download/578/499?inline=1

### 19. 作る人の時間と管理する人の時間（Maker's Schedule, Manager's Schedule）
- 内容: ポール・グレアムが2009年に公開したエッセイである。1時間単位で区切る管理者の時間と、半日単位のまとまりを要する作り手の時間を対比し、会議一つが午後全体を台無しにしうると論じた。
- 核心: 会議のコストは、その長さだけでなく、前後の時間が難しい仕事には短すぎる断片に割れることにある。失敗の型は、細切れの予定を当然とし、深い作業の入る余地を組織として消してしまうことである。
- 教え: 集中を要する仕事には、まとまった時間を制度として確保する。会議は、作り手の時間を割らない位置に寄せる。
- 出典: https://www.pgalmanack.com/essays/makers-schedule

### 20. 平均を出し抜く（Beating the Averages）
- 内容: ポール・グレアムが2001年に公開したエッセイである。自ら創業したViawebでLispを採用し、少人数で競合より速く開発できたという経験を語り、言語の力の差は弱い側からは見えにくいという「Blubのパラドックス」を示した。
- 核心: 馴染みの言語で考える人には、より強力な言語の機能が、価値あるものではなく奇妙なものに見える。失敗の型は、馴染みの道具を基準に他を「不要な機能」と切り捨て、生産性の差に気づかないことである。
- 教え: 道具の評価は、実際に触ってから行う。ただし一企業の経験談なので、採用時は自分の条件で確かめる。
- 出典: https://www.geschichte-der-informatik.de/articles/paul_graham_and_y_combinator/

### 21. 原則に基づく発明（Inventing on Principle）
- 内容: ブレット・ヴィクターによる2012年の講演である。「作り手は、作っているものと即座につながっているべきだ」という自身の原則を、変更の結果がすぐ見える道具の実演で示し、そうした原則を見つけて仕事の指針とする生き方を説いた。
- 核心: 結果がすぐ見えなければ、試すうちに生まれるはずの発想が失われる。失敗の型は、結果を見るまでの待ち時間が長く、試す前に諦める判断が積み重なることである。
- 教え: 開発環境は、変更から確認までの距離で評価する。その距離を縮めることを、設計の質への投資として扱う。
- 出典: https://www.facul.dev/en/talks

### 22. 境界の設計（Boundaries）
- 内容: ゲイリー・バーンハートによる2012年の講演である。部品の境界で単純な値を受け渡す設計を軸に、判断を担う純粋な核と副作用を担う薄い外殻に分ける「関数型コア・命令型シェル」を解説した。
- 核心: テストのしにくさの多くは、テスト技術ではなく境界の置き方の問題である。失敗の型は、副作用が全体に染み出し、どのテストにも大量のモックやスタブが必要になることである。
- 教え: 計算と副作用を分け、境界では値を渡す。テストが書きにくいときは、まず境界を疑う。
- 出典: https://www.facul.dev/en/talks

### 23. 測定で常識を疑うブログ（Dan Luu's Blog）
- 内容: ダン・ルーの個人ブログである。コンピューターの入力遅延、ファイル操作の難しさ、組織の力学などを、実測や文献調査に基づく長文で検証する。
- 核心: 通説は、確かめられるまで仮説にすぎない。失敗の型は、出典のない常識を設計の前提にし、実際とは違う制約の中で最適化を続けることである。
- 教え: 前提は測るか、元の資料に当たってから信じる。特に性能と障害の議論では、測定の条件と方法まで確認する。
- 出典: https://www.alldevblogs.com/blogs/debugging?page=9&sort=newest

### 24. 仕組みを絵で解くブログとZine（Julia Evans' Blog / Wizard Zines）
- 内容: ジュリア・エバンスによるブログと小冊子（Zine）群である。ネットワーク、デバッグ、コマンドラインなどの仕組みを、実例と図解で平易に説明する。「分からない」ことを隠さず、調べて理解する過程も見せる。
- 核心: ブラックボックスに見える仕組みも、観測の道具と好奇心で開けられる。失敗の型は、分からない部分を「そういうもの」として避け続け、障害のたびに手が出なくなることである。
- 教え: 分からない仕組みは、観測と小さな実験で確かめる。理解の手順も共有すると、学びが組織に残る。
- 出典: https://www.alldevblogs.com/blogs/debugging?page=9&sort=newest

### 25. レガシーコード改善ガイド（Working Effectively with Legacy Code）
- 内容: マイケル・フェザーズによる2004年の書籍である。レガシーコードを「テストのないコード」と定義し、現在の振る舞いを記録する仕様化テスト（characterization test）と、依存を断つための接合部（seam）の見つけ方・使い方を体系化した。
- 核心: 安全な変更は、「正しい振る舞い」ではなく「現在の振る舞い」を固定することから始まる。失敗の型は、理解のないまま書き換え、意図しない振る舞いの変化を本番で発見することである。
- 教え: 変える前に、変更箇所の現在の振る舞いをテストで固定する。テストを書けないときは、まず接合部を探して依存を断つ。
- 出典: https://realPython.com/ref/software-engineering-glossary/characterization-test/

### 26. 計測で語る開発組織（Accelerate）
- 内容: ニコール・フォースグレン、ジェズ・ハンブル、ジーン・キムによる2018年の書籍である。複数年のアンケート調査を統計的に分析し、デプロイ頻度、変更のリードタイム、復旧時間、変更失敗率の4指標で測る開発の能力が、組織の業績と関連することを示した。
- 核心: 調査では、速さと安定性は対立せず、成績の良い組織は両方に優れていた。失敗の型は、安定性のために変更を遅らせ、溜まった大きな変更がかえって失敗の危険を高めることである。
- 教え: 変更は小さく頻繁にし、速さと安定性の指標を組で見る。指標は改善のために使い、個人やチームの順位付けには使わない。
- 出典: https://www.huehnken.de/resources/books.html

### 27. チームの形が設計を決める（Team Topologies）
- 内容: マシュー・スケルトンとマニュエル・パイスによる2019年の書籍である。チームの認知負荷を制約とし、ストリームアラインド、プラットフォーム、イネイブリング、コンプリケイテッド・サブシステムの4つの型と、コラボレーション、X-as-a-Service、ファシリテーションの3つの相互作用を定義した。
- 核心: チームの境界と関わり方はシステムの構造に影響するため、認知負荷に収まるよう意図して設計する。失敗の型は、組織図の都合でチームを切り、担当範囲を理解しきれない負荷を負わせることである。
- 教え: チーム設計をアーキテクチャ設計の一部として扱う。担当範囲は認知負荷に収め、チーム間の関わり方も明示する。
- 出典: https://www.huehnken.de/resources/books.html

### 28. コンウェイの法則（Conway's Law / How Do Committees Invent?）
- 内容: メルヴィン・コンウェイが1968年にDatamation誌で発表した論文に由来する。システムを設計する組織は、自らのコミュニケーション構造を写した設計を生み出すと論じた。「コンウェイの法則」の名は、『人月の神話』での紹介を通じて広まった。
- 核心: 設計の境界は、技術的な必然だけでなく、人のつながり方も反映する。失敗の型は、組織を変えずにアーキテクチャだけを変えようとし、境界が元の形へ戻っていくことである。
- 教え: 構造を変えたければ、人のつながり方も合わせて変える。望む構造に組織を合わせる考え方は、後に「逆コンウェイ戦略」と呼ばれるようになった。
- 出典: https://whennotesfly.com/concepts/principles-laws/conways-law-explained

### 29. 本番に耐える設計（Release It!）
- 内容: マイケル・ナイガードによる2007年の書籍である（第2版は2018年）。本番障害の事例をもとに、連鎖障害などの安定性を損なう型と、タイムアウト、サーキットブレーカー、バルクヘッドなどの対策の型を整理した。
- 核心: 機能テストに通ることと、本番で動き続けることは別の性質である。失敗の型は、外部との接続点で応答の遅延や停止を想定せず、一箇所の不調でスレッドや接続が枯渇し、全体へ波及することである。
- 教え: 外部との接続点はすべて障害の入口とみなす。失敗を防ぐだけでなく、失敗が広がらない仕切りを設計する。
- 出典: https://www.google.co.in/books/edition/Release_It_/gMlYEQAAQBAJ?sa=X&ved=2ahUKEwiErqS4r6uXAxVfRjABHczsMXgQiKUDegQIDRAE

### 30. 継続的デリバリー（Continuous Delivery）
- 内容: ジェズ・ハンブルとデイビッド・ファーリーによる2010年の書籍である。ビルド、テスト、デプロイを自動化し、すべての変更を同じ経路で検証する「デプロイメントパイプライン」を軸に、いつでも安全にリリースできる状態を保つ実践を体系化した。
- 核心: リリースの危険は、頻度を下げるのではなく、小さく繰り返して手順を確かなものにすることで減らす。失敗の型は、手作業のリリースを稀に行い、環境差と手順の漏れを当日にまとめて発見することである。
- 教え: 痛みを伴う作業ほど、頻繁に行って自動化する。一度作った成果物を、同じ手順で各環境へ進める。
- 出典: https://www.informit.com/store/continuous-delivery-reliable-software-releases-through-9780321601919

### 31. ドメイン駆動設計（Domain-Driven Design）
- 内容: エリック・エヴァンスによる2003年の書籍である。業務領域のモデルを設計の中心に置き、開発者と業務の専門家が共有する「ユビキタス言語」や、モデルの適用範囲を明示する「境界づけられたコンテキスト」などを示した。
- 核心: モデルと言葉とコードを一致させ、一つのモデルが通用する範囲を明示する。失敗の型は、同じ言葉が部門ごとに違う意味を持つことに気づかず、全社共通の単一モデルに押し込んで矛盾を抱えることである。
- 教え: 業務の言葉をそのままコードに使う。言葉の意味が変わる場所を、境界の候補として扱う。
- 出典: https://bookpeople.com/book/9780321125217

### 32. 退屈な技術を選ぶ（Choose Boring Technology）
- 内容: ダン・マッキンリーが2015年に公開したエッセイである。企業が新しい技術に挑戦できる余力を、数の限られた「イノベーション・トークン」にたとえ、多くの場面では挙動のよく知られた技術を選ぶべきだと論じた。
- 核心: 退屈な技術の価値は、能力だけでなく壊れ方もよく知られている点にある。失敗の型は、課題ごとに最適な道具を個別に選び、監視、運用、習熟のコストを技術の数だけ抱えることである。
- 教え: 新技術は、事業の差別化に効く場所に絞って使う。追加の前に、今ある技術で解けない理由を書き出す。
- 出典: https://www.kirupa.com/build/choose_boring_technology.htm

## 6. ゲームデザイン

### 1. フロー（Flow / Flow: The Psychology of Optimal Experience）
- 内容: 心理学者チクセントミハイが1970年代に提唱し、1990年の同名書で広めた概念である。挑戦と技能が高い水準で釣り合うと人は没入する。易しすぎれば退屈、難しすぎれば不安になる。明確な目標と即時フィードバックも条件になる。
- 核心: 技能は経験とともに上がるため、固定の難しさはやがて退屈側へ寄る。設計は「今の相手」に合わせ続ける制御問題である。失敗の型は、平均的な利用者だけを想定し、多くの人を帯域の外に置くこと。
- 教え: ソフトウェアでも熟練度に応じて提示量と自由度を変える。目標と結果を常に一目で示す。
- 出典: https://falcon.so/resources/game-design/flow-in-games

### 2. 難易度曲線と鋸歯（Difficulty Curve / Sawtooth）
- 内容: 難易度を直線で上げるのではなく、新要素でいったん下げ、練習させ、山を作る鋸歯型が定石の一つである。導入・練習・応用の反復で技能の伸びに追随する。
- 核心: 新しい要素の前では、熟練者もその部分だけ初心者に戻る。山だけを積むと壁になり、平坦だと飽きる。失敗の型は、機能追加のたびに全体の複雑さだけが増えること。
- 教え: 新機能は安全な初期状態から段階的に開く。習熟の山と休息の谷を意図的に置く。
- 出典: https://gamedev-canon.alekseiprikhodko.com/m09-flow-difficulty.html

### 3. チュートリアルはレベルで教える（Tutorial / Teach by Doing）
- 内容: 説明文を先に読ませるより、必要な場面で安全に試させ、次に少し危険にし、最後に組み合わせる。最初に教える項目は、開始に必須の数個へ絞る。
- 核心: 必要になる前の説明は読み飛ばされやすく、忘れられやすい。教える順序は依存関係に従わせる。失敗の型は、全機能を初回に説明し、認知負荷で何も定着しないこと。
- 教え: オンボーディングは実作業の中で、必要な瞬間に一項目ずつ出す。説明画面は最後の手段にする。
- 出典: https://getplaytests.dev/guides/game-tutorial-design

### 4. 導入・試験・ひねり・結合（Introduce, Test, Twist, Combine）
- 内容: 一つの仕組みを単独で安全に紹介し、小さなリスクで試し、条件を一つ変え、既習の仕組みと結合する。この四拍の反復が学習の単位になる。任天堂の開発者が語った「起承転結」型のレベル設計とも通じる。
- 核心: 同時に二つの新しさを入れると、失敗の原因が利用者にも設計者にも分かりにくい。失敗の型は、複合課題でつまずかせ、どの理解が欠けたか診断できないこと。
- 教え: 変更は一度に一つとし、検証も一つずつ切り分ける。複合は単体の成功を確認してから行う。
- 出典: https://appscale.blog/en/blog/onboarding-without-tutorials-level-design-teaching-2026

### 5. 正と負のフィードバックループ（Positive and Negative Feedback Loops）
- 内容: 正のループは優位を増幅して雪だるま化させ、負のループは差を縮めて追いつきを可能にする。制御工学の概念で、ゲームへの応用はマーク・ルブランの1999年のGDC講演などで広まった。リードに意味はあるが安全ではない、という緊張が競争の面白さを支える。
- 核心: 正だけでは序盤で勝敗が決まり、残りが作業になる。負だけでは上達が報われず、無力感が出る。設計判断は、どちらがいつ支配するかである。失敗の型は、片方のループを無自覚に放置すること。
- 教え: 利用量・人気・自動化の増幅には上限と減衰を置く。遅れている側への救済は機会を広げる形にし、先行側の成果を没収しない。
- 出典: https://hayao.dev/docs/codex/pattern-feedback-loops

### 6. ラバーバンディング（Rubber-Banding / Catch-Up Mechanics）
- 内容: 先行者を抑えるか後続を助けて、競争を接戦に保つ仕組みである。負のフィードバックの具体例で、レースゲームの順位に応じたアイテム配分や、コンピューター側の速度補正が代表例である。
- 核心: 補正が露骨だと、努力が無効化されたと感じさせる。失敗の型は、勝っていること自体が不利になり、わざと順位を落とす誘因を作ること。結果を直接書き換えるより、逆転の機会を与えるほうが受け入れられやすい。
- 教え: 自動調整は理由が分かる範囲で行い、上限を設ける。公平に見えることは、数値上の公平さと同じくらい重要である。
- 出典: https://datafield.dev/video-game-design/part-02/chapter-08/

### 7. MDAフレームワーク（Mechanics, Dynamics, Aesthetics）
- 内容: ハニキー、ルブラン、ズベックが2004年のAAAIワークショップ論文で示した分析枠組みである。規則やデータ（Mechanics）、遊ぶ中で生まれる振る舞い（Dynamics）、喚起される感情（Aesthetics）の三層に分ける。設計者は規則の側から、遊び手は感情の側からゲームを見る。
- 核心: 設計者が直接触れるのは規則だけで、体験は振る舞いを介して間接的に生まれる。失敗の型は、機能一覧を体験の設計と取り違えること。層ごとに言葉を分けると議論のすれ違いが減る。
- 教え: 仕様・実際の使われ方・利用者の感情を分けて評価する。直す層を特定してから手を入れる。
- 出典: https://en.wikipedia.org/wiki/MDA_framework

### 8. コアループ（Core Loop）
- 内容: 短い周期で繰り返される、行動・挑戦・報酬・成長の輪である。まず一文で言える輪を決め、その繰り返し自体が楽しいかを確かめる。
- 核心: 周辺機能を増やしても、核の輪が弱ければ続かない。失敗の型は、メニューや設定など、核に到達するまでの摩擦を増やすこと。
- 教え: 製品の中核作業を一文で定義し、そこへの最短経路を守る。追加機能は核の輪を強めるかで判断する。
- 出典: https://mojolabs.nz/cheap-ways-to-make-your-game-feel-better-juice-feedback-and-sound/

### 9. ジュースと手応え（Juice / Game Feel）
- 内容: ジュースは、画面の揺れ、閃光、粒子、音、短い停止など、入力に対して豊かな多感覚フィードバックを返す演出である。2012年の講演「Juice it or lose it」で広く知られた。手応え（Game Feel）はより広い概念で、スウィンクの同名書（2008年）は、実時間の操作、模擬空間、演出による磨き込みの三要素で捉える。
- 核心: 過剰な演出は状態の読み取りを妨げ、酔いや疲労を招く。失敗の型は、空虚な核を演出で覆い、問題の発見を遅らせること。演出は信号を増幅するもので、埋もれさせてはならない。
- 教え: 操作の受理と結果を、即時かつ重要度に比例して返す。演出の強さは調整可能にし、重要な情報が先に読めるようにする。
- 出典: https://falcon.so/resources/game-design/juice

### 10. 動的難易度調整（Dynamic Difficulty Adjustment, DDA）
- 内容: 成績などを測り、難しさを自動で上げ下げして、遊び手を適度な挑戦の範囲に保つ手法である。ハニキーらの2004〜2005年の研究が初期の代表例である。対照的に、難しさの選択を遊び手へ委ねる設計もある。
- 核心: 調整が振動したり、努力と結果の対応を壊したりすると不信を生む。失敗の型は、測れる指標だけに合わせて体験を歪めること。
- 教え: 適応型UIや自動化は、利用者が予測でき、上書きできる範囲に留める。測定指標が目的化していないか点検する。
- 出典: https://www.gdgym.org/elements/334/view

## 7. 建築・都市計画

### 11. パタン・ランゲージ（A Pattern Language）
- 内容: アレグザンダー、イシカワ、シルバースタインらが1977年に刊行した書である。環境に繰り返し現れる問題とその解の要点を、253のパタンとして言語化した。後にソフトウェアのデザインパターンにも影響を与えた。
- 核心: 良い解は、文脈・問題・働く力の釣り合いと一緒に記録しないと再利用できない。失敗の型は、形だけを写し、効いていた条件を落とすこと。
- 教え: 設計知識は「いつ・なぜ効くか・何と組み合うか」まで含めて残す。名前を付けることで議論と再利用が可能になる。
- 出典: https://patternlanguage.f2n.co/about

### 12. 街路の目（Eyes on the Street / The Death and Life of Great American Cities）
- 内容: ジェイン・ジェイコブズが1961年の著書で示した考えである。街路の安全は警察だけでなく、店主や住民や通行人の日常的な視線と、無意識の相互扶助の網が支える。用途が混ざり、時間帯ごとに人がいる街路は自らを見守る。
- 核心: 人を遠ざけて安全を作ろうとすると、見守る目も減り、かえって危険になりうる。失敗の型は、監視の仕組みを足しながら、人がそこにいる理由を消すこと。
- 教え: 健全さは通常の利用の副産物として設計する。異常に気づいてほしい場所に、日常の活動を置く。
- 出典: https://hub.cissychen.com/book-recommendations/city-dwelling-book28.en.html

### 13. 多様性の四条件（Four Generators of Diversity）
- 内容: ジェイコブズが同じ1961年の著書で挙げた、都市の多様性を生む条件である。二つ以上の主要用途の混合、短い街区、新旧の建物の混在、十分な人の密度からなる。古く安い建物は、薄利の営みや新しい試みを受け入れる余地になる。
- 核心: 四条件はすべて必要で、一つ欠けても効果が損なわれるとされる。失敗の型は、効率のために用途を分離し、人のいない時間帯と単調さを作ること。一斉の建て替えも多様性の土台を壊す。
- 教え: 製品や開発者の生態系にも、安く試せる場所と多様な参加者が要る。均質化は短期の整然さと引き換えに回復力を失わせる。
- 出典: https://skillmd.com/skills/abhinavbwj/urban-design-foundations

### 14. 都市のイメージと可読性（The Image of the City / Legibility）
- 内容: ケヴィン・リンチが1960年の著書で、ボストン、ジャージーシティ、ロサンゼルスの調査から示した。人が抱く都市の像は、道（paths）・境界（edges）・地区（districts）・結節点（nodes）・目印（landmarks）の五要素で整理できる。可読性とは、各部分を見分け、一貫した像にまとめやすい性質である。
- 核心: 案内表示を増やす前に、構造そのものが読めるかを疑う。失敗の型は、すべての場所が同じ顔をしていて現在地が分からないこと。
- 教え: ソフトウェアにも道・地区・目印に当たる構造が要る。現在地と全体像を対で示す。
- 出典: https://mainstreetindependent.com/papers/lynch-image-of-the-city

### 15. 輝く都市と機能分離の失敗（Ville Radieuse / Radiant City）
- 内容: ル・コルビュジエが1930年代に提唱した都市像で、1935年に同名書が刊行された。用途ごとに区域を分け、高層棟を緑地に置き、衛生・日照・交通効率を目指した。計画そのものは実現しなかったが、戦後の住宅団地や都市計画に影響し、街路の生活を失わせたと批判された。
- 核心: 一機能一区画は計画者には扱いやすいが、複数の目的が重なる人の営みを切り捨てやすい。失敗の型は、測れる目的だけで最適化し、それ以外の価値を考慮の外に置くこと。
- 教え: 関心の分離は境界の設計であって、相互作用の禁止ではない。分けたもの同士の接点も設計する。
- 出典: https://www.dcaplanning.com.au/post/le-corbusier-s-radiant-city-concept-what-worked-and-what-went-wrong

### 16. モデュロール（Modulor）
- 内容: ル・コルビュジエが1940年代に考案した、人体寸法と黄金比、フィボナッチ数列に基づく寸法体系である。建築や工業製品の寸法に一貫した比例を与え、標準化と人間尺度の両立を狙った。基準は身長183cm（当初案は175cm）の男性像である。
- 核心: 基準の人体を一つに固定すると、そこから外れる人を設計から排除しやすい。失敗の型は、一つの理想像を普遍とみなすこと。尺度の一貫性と多様な人への適合は別の課題である。
- 教え: デザインシステムの寸法体系は有効だが、想定する基準利用者を明示する。基準から外れる人を後付けでなく最初から含める。
- 出典: https://davidcharlesfox.com/le-corbusier-the-picasso-of-architecture-and-his-radiant-cities/

### 17. 建物のあいだの生活（Life Between Buildings / Livet mellem husene）
- 内容: ヤン・ゲールが1971年にデンマーク語で刊行し、1987年に英訳された書である。屋外活動を必要活動・任意活動・社会活動に分ける。必要活動は環境の質にあまり左右されないが、任意活動は質に強く依存し、社会活動は人が居合わせ、とどまることで間接的に増える。
- 核心: ゲールは、まず生活、次に空間、最後に建物という順序を説く。逆にすると、立派だが使われない場所になりやすい。失敗の型は、物体だけを設計し、滞留の理由を設計しないこと。
- 教え: 機能の器より、人の営みが起きる条件を先に設計する。必須の操作だけでなく、自発的な利用が増えるかで質を測る。
- 出典: https://www.studiomatrx.org/students/urban-design-and-planning/public-life-and-human-scale

### 18. 環境設計による犯罪予防（CPTED / Crime Prevention Through Environmental Design）
- 内容: 自然な監視、領域性の明示、接近の制御、維持管理により、犯罪の機会を減らす設計手法である。名称は犯罪学者C・レイ・ジェフリーの1971年の著書に由来し、オスカー・ニューマンの「守りやすい空間」（1972年）とともに発展した。
- 核心: 壁や鍵だけに頼らず、通常の利用が安全を支えるようにする。境界が曖昧な場所は、誰の責任でもなくなり荒れやすい。失敗の型は、防御を強めるほど正規の利用が不便になり、人の目が消えること。
- 教え: セキュリティは利用の流れに組み込み、正規の道を最も楽な道にする。所有と責任の境界を見える形にする。
- 出典: https://www.wbdg.org/article/resources/crime-prevention-environmental-design

### 19. 高度近代主義と実践知（Seeing Like a State / High Modernism and Metis）
- 内容: ジェームズ・C・スコットが1998年の著書で、国家主導の大規模計画が失敗した理由を論じた。統治のために現実を単純化して読みやすくする計画は、現場の実践知（メティス）を無視すると破綻しやすい。第4章はル・コルビュジエやブラジリアを例に、見た目の幾何学的秩序と実際の機能を同一視する発想を批判する。
- 核心: 読みやすくすること自体が悪いのではない。単純化に、設計への過信、強制力、抵抗できない社会が重なると惨事になりうる。失敗の型は、地図の整然さを現地の実態と取り違え、例外処理の余地を削ること。
- 教え: ダッシュボードの指標は現実の代わりではない。現場の裁量、例外の受け皿、異議を伝える経路を設計に残す。
- 出典: https://www.thirdcarriageage.com/2026/03/seeing-like-state-chapter-4.html

### 20. パタンの網と規模の階層（Pattern Network / Scales）
- 内容: 『パタン・ランゲージ』の253のパタンは、町・建物・施工の順に、大きな規模から小さな規模へ並ぶ。各パタンは、自分が補完する上位のパタンと、自分を補完する下位のパタンを参照し、全体が網をなす。
- 核心: 大きな決定は小さな場所の質を制約し、小さな質の積み重ねが全体を完成させる。失敗の型は、全体計画と詳細設計が互いを参照せず、各層は正しいのに全体が機能しないこと。
- 教え: アーキテクチャの決定は、画面の細部まで影響を追跡する。層ごとの正しさと全体の整合を分けて点検する。
- 出典: https://patternlanguage.f2n.co/patterns

### 21. 都市はツリーではない（A City Is Not a Tree）
- 内容: アレグザンダーが1965年に『Architectural Forum』誌で発表した論文である。長い年月で育った都市は、要素の集まりが重なり合うセミラティス構造を持つ。一方、計画された都市の多くは、重なりのないツリー構造になっていると論じた。
- 核心: ツリーは頭の中で扱いやすいため、設計者は無意識に選びやすい。失敗の型は、整理のしやすさを現実の構造と取り違え、部分同士の重なりを断ち切ること。
- 教え: フォルダ、組織、モジュールの階層は一つの見方にすぎない。階層をまたぐ関係を例外扱いせず、必要な重なりは明示的に設計する。
- 出典: https://fenix.tecnico.ulisboa.pt/downloadFile/1126518382241329/Christopher_Alexander_A_city_is_not_a_tree.pdf

### 22. 建物はいかに学ぶか（How Buildings Learn / Shearing Layers）
- 内容: スチュアート・ブランドが1994年の著書で、建物が完成後にどう変化するかを論じた。フランク・ダフィーの考えを発展させ、敷地・構造・外装・設備・間取り・家具備品の六層が、それぞれ異なる速さで変わると整理した。
- 核心: 変化の速い層と遅い層を密着させると、小さな更新が大工事になる。失敗の型は、完成時の姿だけを最適化し、使われながら変わることを想定しないこと。
- 教え: 変更頻度の違う部分を分離し、速い層を遅い層に埋め込まない。リリース後の改修しやすさを設計の評価軸に入れる。
- 出典: https://assemblyhq.com/guides/how-we-think/pace-layering

## 8. 軍事・物流

### 23. OODAループ（OODA Loop / Observe, Orient, Decide, Act）
- 内容: 米空軍のジョン・ボイドが提唱した、観察・情勢判断・決定・行動の循環である。相手より速く適切に回すと、相手の判断は現実に追いつかなくなる。中核は判断の質を決める情勢判断であり、単なる速度競争ではない。
- 核心: 観察が古い、または判断の枠組みが誤っていると、速く回すほど誤りが増幅される。失敗の型は、観察と情勢判断を省いて行動だけを速くすること。
- 教え: 計測の鮮度と解釈の枠組みを先に整える。決定は仮説、行動は検証と捉え、結果を次の観察へつなぐ。
- 出典: https://assemblyhq.com/guides/how-we-think/ooda-loop

### 24. 任務指揮（Mission Command）
- 内容: 上位者が意図・目的・制約を示し、実行方法は現場に委ねる指揮方式である。ドイツ軍の任務戦術（23）の影響を受け、米英などの軍が教義に取り入れた。計画が崩れても、現場は意図に沿って自ら動ける。
- 核心: 手順を細部まで縛ると、想定外の事態で全員が止まる。意図が曖昧だと、各自の行動がばらばらになる。失敗の型は、意図なき委任と裁量なき統制の両極端である。
- 教え: 仕様では目的・制約・完了条件を明確にし、手段には裁量を残す。例外時の判断基準を先に共有する。
- 出典: https://en.wikipedia.org/wiki/Mission_command

### 25. 任務戦術（Auftragstaktik / Mission-Type Tactics）
- 内容: 19世紀のプロイセン軍で発達した、目標を与えて達成方法は部下に決めさせる伝統である。命令の文言より発令者の意図を重んじ、状況が変わって命令が意図に合わなくなれば、命令から離れて目的を果たす判断も認められた。
- 核心: 成立には、上位の指揮官の視点で考える訓練と、責任を引き受ける文化が要る。失敗の型は、訓練も信頼もないまま形式だけを真似て放任すること。
- 教え: 自律は、教育と共通理解への投資があって初めて機能する。委任の範囲と責任の所在を明示する。
- 出典: https://en.wikipedia.org/wiki/Auftragstaktik

### 26. 摩擦と戦場の霧（Friction and Fog of War / On War）
- 内容: クラウゼヴィッツの遺著『戦争論』（1832年から刊行）に由来する概念である。摩擦は疲労・天候・誤解・故障などの小さな困難の積み重なり、霧は情報の不確実さを指す。「戦場の霧」という定型句は、同書の霧の比喩をもとに後世に広まった。
- 核心: 紙の上では単純なことが、現実では困難になる。すべてが順調に進む前提の計画は、小さなずれの累積で崩れる。失敗の型は、余裕を無駄とみなして削り、最初の想定外で連鎖停止すること。
- 教え: 計画には、摩擦を吸収する余裕と、情報が欠けたときの既定動作を含める。単純に見える手順も現場の条件で検証する。
- 出典: https://acoup.blog/2022/03/25/miscellanea-a-very-short-glossary-of-military-terminology/

### 27. 補給が作戦を決める（Logistics / Amateurs Talk Tactics, Professionals Talk Logistics）
- 内容: 弾薬・燃料・食料・医療・修理部品の流れが止まれば、優れた部隊も動けない。作戦の到達距離と持続期間は補給に強く制約される。原題の「素人は戦術を語り、玄人は兵站を語る」は広く引用される格言だが、最初の発言者は確定していない。
- 核心: 前線の能力だけを数え、それを支える後方を数えない計画は持続しない。失敗の型は、目立つ機能に投資し、運用・保守・供給の容量を後回しにすること。
- 教え: 機能追加は、運用コストと供給経路まで含めて見積もる。持続可能性も性能の一部として扱う。
- 出典: https://vectree.io/c/military-theory

### 28. 歯と尾の比率（Tooth-to-Tail Ratio）
- 内容: 直接戦う部分（歯）と、それを支える後方部分（尾）の比率である。装備が複雑になるほど尾は大きくなる傾向があり、現代の軍では尾が過半を占めることも多い。数値は、何を尾に数えるかで大きく変わる。
- 核心: 尾の肥大は単なる無駄ではなく、複雑さの代償でもある。補給線が伸びるほど、輸送自体が燃料などの補給品を消費する。失敗の型は、尾を削って見かけの効率を上げ、継戦能力を失うこと。
- 教え: 本体機能と支援基盤の比率を把握し、複雑さが支援コストをどれだけ増やすかを測る。規模を拡大する前に供給の上限を確認する。
- 出典: https://vectree.io/c/military-logistics-mathematics

### 29. 分散と冗長な補給網（Dispersed and Redundant Supply Chains）
- 内容: 集中した拠点は攻撃に弱い。そこで補給網を分散し、現地製造や分散型エネルギーで長い供給線への依存を減らす考え方である。経路と拠点が多い網は、一部を断たれても機能を保ちやすい。
- 核心: 平時の効率では集中が有利なことが多いが、単一拠点の喪失で全体が止まりうる。失敗の型は、平時の最適化と引き換えに有事の脆弱性を抱え込むこと。分散には、全体を調整する仕組みも要る。
- 教え: 単一障害点を洗い出し、代替経路を平時から使って動く状態に保つ。冗長化のコストは保険料として明示する。
- 出典: https://periplo.us/periplous-llc-blog/military-adaptation-and-commercial-opportunity

### 30. 縦深防御と予備（Defense in Depth / Reserves）
- 内容: 一線で止めきろうとせず、複数の層で相手を遅らせて消耗させ、予備で反撃する防御である。一つの層が破られても全体が崩壊しないように重ねる。
- 核心: 同種の層をいくら重ねても、共通の弱点を突かれれば同時に破れる。失敗の型は、最強の一枚壁に賭けることと、予備を序盤で使い切ること。
- 教え: 防御・検知・復旧を、弱点を共有しない複数の層で構成する。予備容量を通常運用で食い潰さない。
- 出典: https://battalionix.com/defense-in-depth-doctrine/

### 31. 攻勢の限界点（Culminating Point of Attack）
- 内容: クラウゼヴィッツが『戦争論』で論じた概念である。攻勢は進むほど補給線が伸び、損耗と摩擦が積み重なる。ある点を過ぎると優位が失われ、反撃に脆くなる。
- 核心: 成功の勢いで限界を越えると、勝ちが敗北に転じうる。失敗の型は、進捗だけを見て、残る余力と補給の細りを見ないこと。
- 教え: 拡張の前に停止条件と撤退条件を決める。余力が尽きる前に区切りを付け、態勢を立て直す。
- 出典: https://stochology.org/02-friction-fog-and-the-illusion-of-the-plan.html

### 32. 指揮統制の統合と分散の両立（Command and Control / Dispersed Execution）
- 内容: 部隊と補給は分散させ、指揮統制に必要な情報は共有して全体像を保つ考え方である。分散が無秩序に陥らないよう、両者を対で設計する。
- 核心: 分散だけでは協調が崩れ、統合だけでは中枢が単一障害点になる。失敗の型は、どちらか一方に寄せること。共通の状況認識が分散実行を可能にする。
- 教え: 実行は分散し、観測・用語・状態の表現は統一する。共有基盤が止まっても、現場が一定期間は動けるようにしておく。
- 出典: https://www.armyupress.army.mil/Journals/Military-Review/English-Edition-Archives/March-April-2022/Jaksha/

## 9. 生物学

### 33. 自然選択（Natural Selection / On the Origin of Species）
- 内容: ダーウィンが『種の起源』（1859年）で体系的に論じた進化の仕組みである。個体間に遺伝する変異があり、それが生存や繁殖の差につながると、有利な形質が世代を追って集団に広がる。適応度は強さではなく、繁殖の成功で測る。
- 核心: 変異は必要に応じて生まれるわけではなく、選択は設計者ではなく篩として働く。失敗の型は、望む結果を直接作ろうとして、変異の供給と選択圧の設計を怠ること。
- 教え: 多様な案を出し、実測で篩にかけ、良いものを継承する循環で改善する。何が残るかは評価環境に左右されるため、評価環境も設計対象とする。
- 出典: https://en.wikipedia.org/wiki/Selection_(evolution)

### 34. 適応度は文脈依存（Fitness / Variation, Inheritance, Selection）
- 内容: ある環境で有利な形質も、環境が変われば不利に転じうる。進化するのは個体ではなく集団であり、自然選択のほか、遺伝的浮動のような偶然も集団を変える。
- 核心: 現在の環境への過度な特化は、環境が変わったときの脆さになる。失敗の型は、一つの指標で勝者を固定し、多様性を失うこと。
- 教え: 現在の最適解にすべてを賭けず、代替案と多様性を保つ。評価条件は変わるものとして設計する。
- 出典: https://biology2u.com/school/ch14/

### 35. クローン選択と免疫記憶（Clonal Selection / Immunological Memory）
- 内容: バーネットが1957年に提唱したクローン選択説を基礎とする。抗原に合う受容体を持つリンパ球が選ばれて増殖し、効果細胞と長命の記憶細胞に分化する。同じ抗原に再び出会うと、より速く強く応答できる。
- 核心: 多様な受容体は抗原に出会う前から用意されており、抗原は合うものを選んで増やす。B細胞ではその後も変異と選択が続き、抗体の親和性が高まる。失敗の型は、汎用の応答だけに頼り、経験を記憶に変えないこと。
- 教え: 障害対応は検知・増幅・記憶の三点で設計する。過去の事例を、検知規則や手順書など次回すぐ使える形で残す。
- 出典: https://www.chathonu.com/learn/topic-anatomy-physiology-adaptive-immunity.html

### 36. 自己と非自己の寛容（Self-Tolerance / Central and Peripheral Tolerance）
- 内容: 受容体は無作為に作られるため、自己に反応するものも生じる。胸腺（T細胞）と骨髄（B細胞）で自己反応性の強い細胞を除くなどし、すり抜けた細胞は末梢で抑える。この二段構えが破綻すると、自己免疫疾患につながりうる。
- 核心: 強力な防御は、味方を攻撃する危険と表裏一体である。失敗の型は、検知感度だけを上げ、誤検知を抑える層を持たないこと。
- 教え: 自動遮断や自動修正には、正常系を守る除外と抑制の仕組みを組み合わせる。誤作動の被害を設計時に見積もる。
- 出典: https://esoterica.vercel.app/read/synthesis/immunology-the-mechanism.md

### 37. 蟻の採餌とフェロモン（Ant Foraging / Pheromone Trail）
- 内容: 多くの蟻は、餌を見つけると道にフェロモンを残し、他の個体がそれを辿って補強する。短い経路ほど往復が速く、痕跡が早く濃くなるため、短い経路が選ばれやすい。この仕組みは、ドリゴらが1990年代初頭に提案した蟻コロニー最適化の着想源となった。
- 核心: 誰も全体地図を持たないまま、局所の痕跡から経路が選ばれる。ただし最短経路が保証されるわけではなく、先に強化された経路に固着することもある。アルゴリズムでは、蒸発（減衰）を明示的に入れて固着を抑える。失敗の型は、成功履歴を減衰させず、環境変化に追随できなくなること。
- 教え: 利用履歴に基づく推薦や経路選択には減衰を入れる。一定の無作為な探索を残し、固着を防ぐ。
- 出典: https://www.biomimetics.dev/pages/blog/ant-colony-optimization.html

### 38. スティグマジー（Stigmergy）
- 内容: 生物学者グラッセが、シロアリの巣作りの研究から1959年に提唱した概念である。個体同士が直接指示し合うのではなく、環境に残された痕跡が次の行動を誘発する間接的な協調を指す。
- 核心: 共有環境の状態が通信媒体になるため、痕跡の見え方と寿命が協調の質を左右する。失敗の型は、状態が各所に隠れ、他者が痕跡を読めないこと。
- 教え: 作業状態を共有の場所に見える形で残し、引き継ぎと並行作業を助ける。痕跡には更新時刻と失効条件を付ける。
- 出典: https://starforge-atelier.online/atlas/entries/ant-colony/

### 39. 社会性免疫（Social Immunity）
- 内容: 社会性昆虫などが、個体の免疫に加えて群れとして病気に抗う仕組みである。クレマーらが2007年の総説で枠組みを整理した。仲間の体の清掃、死体の除去、巣の消毒、接触の調整などが組み合わさる。病原体への低用量の曝露が、仲間の抵抗力を高める例も報告されている。
- 核心: 防御は単一の壁ではなく、検知・隔離・清掃・備えの積み重ねである。失敗の型は、感染源を通常運用の中に置いたまま、個別の治療だけを強めること。
- 教え: 障害や不正は隔離し、影響範囲を清掃し、教訓を全体に共有する。個々の対策と集団の手順を両方持つ。
- 出典: https://neoledragon.ca/colony-and-quarantine

### 40. 恒常性と負のフィードバック（Homeostasis / Negative Feedback）
- 内容: 体温などの内部変数を、感覚器・制御中枢・効果器の輪で一定の範囲に保つ仕組みである。「ホメオスタシス」は、生理学者キャノンが1920年代に名付けた。ずれを打ち消す向きに働くことで、状態を安定させる。
- 核心: 遅延が大きいまま利得を上げすぎると、負のフィードバックでも振動する。発熱のように、設定値自体が動く場合もある。失敗の型は、測定が不十分なまま操作だけを強めることと、設定値を疑わないこと。
- 教え: 自動制御は、測定・目標・操作・遅延を一組として設計する。目標値の妥当性も定期的に見直す。
- 出典: https://learn.nerdative.com/biology/lesson/SYS_3/

### 41. 複雑適応系と自己組織化（Complex Adaptive Systems / Self-Organization）
- 内容: 多数の要素が局所規則で相互作用し、中央の指揮者なしに全体の秩序が生まれる系である。免疫系や蟻の群れが代表例で、要素が経験や選択を通じて振る舞いを変える点に特徴がある。
- 核心: 全体の振る舞いは、個々の要素を足し合わせても予測できない。失敗の型は、局所規則の相互作用を検証せず、全体を直接設計したつもりになること。
- 教え: 分散システムでは、局所規則とその相互作用をシミュレーションと本番の観測で確かめる。創発を放置の言い訳にせず、規則と制約を設計する。
- 出典: https://github.com/docxology/biology_textbook/blob/HEAD/docs/manuscript/unit_0/complex_adaptive_systems.md

### 42. 創発と適応の共通構造（Complexity / Emergence and Adaptation）
- 内容: メラニー・ミッチェルの『Complexity: A Guided Tour』（2009年）が扱う主題である。蟻の群れ・免疫系・脳・経済など、単純な要素の集団が情報を処理し、適応するように見える現象に共通する原理を探る。これらの系では、情報が個々の要素ではなく、集団の統計的な状態に表れる。
- 核心: 比喩としての類似と、仕組みとしての同型は混同しやすい。失敗の型は、生物の言葉を借りただけで設計が進んだ気になること。
- 教え: 借りた概念は、変数・規則・測定方法まで具体化してから採用する。比喩は仮説であって結論ではない。
- 出典: https://hub.cissychen.com/deep-reading/complexity-guided-tour-read75.en.html

## 10. 経済学・市場設計

### 43. メカニズムデザイン（Mechanism Design）
- 内容: 与えられた規則の下で行動を予測する通常のゲーム理論とは逆に、各自が自己利益で動いても望む結果になるよう、規則そのものを設計する分野である。ハーヴィッツが基礎を築き、マスキン、マイヤーソンとともに2007年のノーベル経済学賞を受けた。
- 核心: 参加者は設計者の意図ではなく自分の得で動く。失敗の型は、善意や正確な申告を前提に制度を作り、戦略的行動で崩れること。
- 教え: 利用者・開発者・提供者の誘因を先に書き出し、規則がその行動をどう変えるか検証する。お願いより仕組みで守る。
- 出典: https://technav.ieee.org/topic/mechanism-design/

### 44. 誘因整合性と顕示原理（Incentive Compatibility / Revelation Principle）
- 内容: 正直な申告が各自にとって最善になる制度を誘因整合的という。顕示原理は、ある制度の均衡で実現できる結果は、正直な申告が均衡となる直接メカニズムでも実現できることを示す。
- 核心: 正直さは性格ではなく制度の性質である。失敗の型は、申告を信じる前提で集計し、虚偽申告の得を放置すること。参加した方が得になるという条件（参加制約）も別に要る。
- 教え: 入力や評価の仕組みは、嘘をつく得がないかで点検する。正直な利用が最も楽な経路になるよう設計する。
- 出典: https://abstractopedia.org/primes/incentive_compatibility/

### 45. 第二価格オークションとVCG（Vickrey Auction / Vickrey-Clarke-Groves）
- 内容: 最高入札者が二番目に高い入札額を払う封印入札では、各自の評価額が他者に左右されない場合、評価額どおりの入札が支配戦略になる（Vickrey, 1961年）。VCGはこれを一般化し、各参加者に、自分の参加が他者に与える損失分を負担させる。
- 核心: 支払い規則の小さな違いが申告の正直さを決める。一方、VCGには収支が均衡するとは限らない、談合に弱いといった実務上の限界がある。失敗の型は、理論の美しさに引かれて運用条件を忘れること。
- 教え: 価格・優先度・割当の規則は、参加者の申告行動まで含めて評価する。理論上の最適と運用可能性を分けて考える。
- 出典: https://sigmasquared.co/education/mechanism-design

### 46. 安定マッチングと繰延受諾（Stable Matching / Deferred Acceptance）
- 内容: 双方の希望順位をもとに、現在の相手より互いを好む組が残らない「安定」な組み合わせを、提案と仮保持の反復で求めるアルゴリズムである。GaleとShapleyが1962年の論文で示し、研修医の配属や学校選択の制度に応用された。
- 核心: 結果は提案側に有利になり、正直な申告が最善と保証されるのも基本モデルでは提案側だけである。誰に提案権を与えるかで分配が変わる。失敗の型は、割当を単なる最適化とみなし、離反の誘因を見ないこと。
- 教え: 割当問題では効率だけでなく、参加者が抜けたくならない安定性を見る。手続きの非対称性が結果を左右する。
- 出典: https://www.nobelprize.org/uploads/2018/06/popular-economicsciences2012.pdf

### 47. 市場の厚み・混雑・安全性（Market Thickness, Congestion, Safety）
- 内容: ロスが市場設計の実務から整理した条件である。市場が働くには、十分な参加者（厚み）、厚みが招く混雑の処理、希望を正直に表しても損をしない安全性が要る。中央の清算機構が、機能不全に陥った市場を立て直した例がある。
- 核心: 参加者を集めるだけでは、混雑で処理が崩れ、駆け引きが横行する。失敗の型は、規模の拡大を成功とみなし、処理容量と規則の安全性を追随させないこと。
- 教え: プラットフォームは、参加者数・処理能力・正直な利用の安全性を三点セットで設計する。混雑は設計変数である。
- 出典: https://web.stanford.edu/~alroth/papers/GaleandShapley.revised.IJGT.pdf

### 48. レモン市場と逆選択（The Market for Lemons / Adverse Selection）
- 内容: 買い手が品質を見分けられないと平均的な品質に見合う価格しか付かず、良品の売り手が退出して低品質品が残りやすくなる。アカロフが1970年の論文で中古車市場を例に示した。
- 核心: 価格が品質を伝えられなくなると、市場は縮小し、極端な場合は成立しなくなる。失敗の型は、平均で一律に扱い、良い参加者を追い出すこと。認証・保証・開示が対抗策になる。
- 教え: 品質が見えない場では、検証可能な信号と保証を用意する。良い提供者が残る条件を先に守る。
- 出典: https://www.pearson.com/channels/microeconomics/study-guides/lecture-12-information-asymmetry-and-market-failure

### 49. モラルハザードとプリンシパル・エージェント（Moral Hazard / Principal-Agent Problem）
- 内容: 契約後の行動が相手から見えず、結果の負担も他者に及ぶとき、行動する側は注意や努力を減らしやすい。委任する側（プリンシパル）と受ける側（エージェント）の利害のずれと情報の差から生じる。
- 核心: 人格の問題ではなく委任の構造の問題である。失敗の型は、監視を強めるだけで、負担と報酬の配分を設計しないこと。逆に、測りやすい成果だけに報酬を連動させると、測れない仕事がおろそかになる。
- 教え: 外注・自動化・権限委譲では、結果の責任と行動の観測可能性を対で設計する。負担のない所では注意が薄れやすい。
- 出典: https://ai-blog.mikeorozco.dev/articles/principal-agent-problem-when-interests-diverge/

### 50. 外部性（Externalities）
- 内容: 取引の当事者でない第三者に、価格に反映されない費用や便益が及ぶ現象である。社会的に望ましい量と比べ、負の外部性があれば過剰に、正の外部性があれば過少に生産される。
- 核心: 私的費用と社会的費用（または便益）の差が歪みを生む。失敗の型は、自チームの損益だけを最適化し、他者へ押し付けた費用を数えないこと。
- 教え: 設計判断では影響を受ける関係者を列挙し、外部費用を価格や評価に織り込む。共有資源の消費には上限か対価を付ける。
- 出典: https://drgarglearning.com/library/principles-of-economics/book/ch10

### 51. 公共財・フリーライダー・共有地の悲劇（Public Goods / Free Rider / Tragedy of the Commons）
- 内容: 利用者を排除できず、利用が競合しない公共財は、ただ乗りにより供給不足になりやすい。排除が難しく、利用が競合する共有資源は、過剰利用で枯渇しやすい。後者はハーディンの1968年の論文「共有地の悲劇」で広く知られる。
- 核心: 個人には合理的な行動が、全体では損失を招く。ただし悲劇は必然ではなく、オストロムは『Governing the Commons』（1990年）で、利用者自身の規則により共有資源が長く維持された事例を示した。失敗の型は、維持を善意に任せ、利用だけを自由にすること。
- 教え: 共通ライブラリでは維持の担い手不足を、共有インフラでは容量の使いすぎを警戒する。それぞれに負担配分と利用規則を明示する。
- 出典: https://ib.wyattau.com/economics/1-microeconomics/market-failure/

### 52. シグナリング（Signaling / Job Market Signaling）
- 内容: 相手から見えない能力を、能力の高い者ほど低い費用で行える行動によって示す仕組みである。スペンスの1973年の論文は、教育が生産性を高めないと仮定しても、学歴が能力の信号として働きうることを示した。
- 核心: 信号が能力を見分ける力を持つのは、能力によって信号の費用に十分な差があるときである。失敗の型は、費用だけ高い儀式を増やし、実質の能力と無関係な負担競争を招くこと。私的には合理的でも、社会的には無駄になりうる。
- 教え: 評価指標は、真の品質を持つ者ほど満たしやすいかで点検する。指標の攻略が目的化していないか見る。
- 出典: https://unseel.com/economics/signaling-theory

## 11. 職人・現場の段取り一般論
12. 新しい言語の設計資料（2026年）

### 53. 段取り八分仕事二分（Dandori Hachibu / Preparation Is Eight-Tenths of the Work）
- 内容: 仕事の出来は着手前の準備で大きく決まるという、現場で言い習わされてきた言葉である。八分・二分は実測値ではなく比喩である。材料や工具だけでなく、工程・品質・人員・設備の条件を先に合わせ、手戻りと待ちを減らす。
- 核心: 段取りとは、早く始めることではなく、迷わず始められる状態を作ることである。失敗の型は、着手してから必要なものを探し、判断を作業中に先送りすること。
- 教え: 実装前に前提条件・順序・完了条件をそろえる。準備の質が実行の速度と品質を大きく左右する。
- 出典: https://www.g-f-consulting.com/dandorihatibu/

### 54. 段取りの確認順序（Order of Preparation Checks）
- 内容: まず工程と納期、次に図面・品質・変更点、最後に人・材料・工具を確認するという進め方である。確認項目を増やすだけでなく、順番を決めることで判断漏れを減らす。
- 核心: 物から集め始めると、全体の流れや品質条件の見落としに気付きにくい。失敗の型は、「前と同じ」という口頭判断で版や変更点を取り違えること。
- 教え: 作業は全体の流れ、品質条件、資源の順に確認する。変更点は着手前に明示して共有する。
- 出典: https://www.g-f-consulting.com/dandorihatibu/

### 55. 養生（Surface Protection）
- 内容: 工事中に、既存の床・壁・設備・共用部を傷・汚れ・粉じん・衝撃から守る保護作業である。範囲の計画、資材の選定、施工、点検、撤去までを含む。コンクリートの硬化を助ける「養生」（curing）とは別の意味である。
- 核心: 守る対象・期間・素材の組み合わせで方法が決まり、貼ればよいわけではない。失敗の型は、本作業だけを見て周囲の既存物を傷つけ、補修と遅延を招くこと。
- 教え: 変更作業では、触らない部分の保護を先に設計する。正常に動いている既存部分を壊さないことも品質の一部である。
- 出典: https://mirix.co.jp/column/interior-protection-guide/

### 56. 養生の目的は後工程の保護（Protection for Later Processes）
- 内容: 養生の目的は、施工済み部分の保護、粉じんの拡散防止、補修費と工期遅れの防止の三つに整理できる。目の前の作業のためだけでなく、後工程の不具合を先回りして防ぐ対策である。
- 核心: 保護を省いて浮かせた手間は、補修と手戻りでそれ以上の負担になりうる。失敗の型は、自分の工程の完了だけを見て、次工程へ傷と汚れを渡すこと。
- 教え: 引き渡し時の状態を工程の完了条件に含める。後工程の手間を減らす準備が全体を速くする。
- 出典: https://kyujin-crew.net/blog/detail.html&id=196

### 57. 5Sと異常の見える化（5S / Seiri, Seiton, Seiso, Seiketsu, Shitsuke）
- 内容: 整理（不要物を除く）、整頓（使いやすく置く）、清掃（掃除し点検する）、清潔（前の三つを維持する）、躾（決まりを習慣にする）からなる職場づくりの活動である。単なる片付けではなく、異常が目で見て分かる状態を作る。
- 核心: 整理を飛ばして整頓すると、不要物まで並べる無駄が生じる。失敗の型は、一時的なキャンペーンで終わり、維持の仕組みがないこと。順序と継続が要である。
- 教え: 作業環境の正常状態を定義し、逸脱が一目で分かるように保つ。探し物の時間は設計で減らせる無駄である。
- 出典: https://yachiyo-sol.com/library/5s-towa/

### 58. 定位置と表示（Fixed Location and Visual Management）
- 内容: 置き場・品目・量を決めて表示し、誰でもすぐ取り出せ、不足や過剰が見える状態にする。必要に応じて通路や色分けも定める。清掃は点検を兼ね、異常の兆候を拾う。
- 核心: 置き場所が個人の記憶にしかないと、担当交代で崩れる。失敗の型は、整然としていても表示がなく、本人以外には読めないこと。ルールは守れる仕組みと一体で設計する。
- 教え: ファイル・設定・手順の置き場、名前、量の上限を決める。清掃に当たる定期点検で異常を早期に拾う。
- 出典: https://daydo.jp/media/5s-activities-at-toyota/

### 59. ポカヨケ（Poka-Yoke / Mistake-Proofing）
- 内容: うっかりミスを人の注意ではなく仕組みで防ぐ考え方で、新郷重夫が1960年代に体系化したとされる。逆向きには入らない治具のようにミスを起こせなくする方法と、数や重量の異常で停止・警報を出し、すぐ気付かせる方法がある。
- 核心: 最も強いのは、そもそも間違えられない構造である。検知はそれに次ぎ、注意喚起や教育は補助策にとどまる。失敗の型は、ミスのたびに人を責め、工程を変えないこと。
- 教え: 型・入力検証・確認手順では、間違った状態を作れない構造を最優先にする。注意書きだけで防ごうとしない。
- 出典: https://shirasusolo.net/statistics/practical-qc/post-9789/

### 60. かんばんとプル生産（Kanban / Pull System）
- 内容: 後工程が必要な分だけ前工程から引き取り、前工程は引き取られた分だけ作る仕組みである。かんばんは部品に付いて流れ、部品が使われると外されて前工程側へ戻り、次の運搬や生産の指示になる。その枚数が工程間在庫の上限を決める。
- 核心: 実需を見ずに計画だけで押し込むと、作りすぎと滞留を生みやすい。失敗の型は、カードや板の形だけをまねて上限を守らないこと。上限を決め、使われた分だけ補充するのが本質である。
- 教え: 仕掛かり作業数に上限を置き、完了が次の作業を引き取る流れにする。待ち行列は上限で制御する。
- 出典: https://shindanshilog.com/jit-kanban/

### 61. ジャスト・イン・タイム（Just-In-Time, JIT）
- 内容: 必要な物を、必要なときに、必要な量だけ生産・供給する考え方である。自働化と並ぶトヨタ生産方式の二本柱の一つで、かんばんはその実現手段に当たる。在庫を一律にゼロにするのではなく、持つ量と場所を決め、引き取られた分を補充する。
- 核心: 生産量と種類の平準化が前提であり、需要のばらつきをそのまま上流へ流すと崩れる。失敗の型は、在庫ゼロを目的化して余裕を全て無駄とみなし、変動への耐性を失うこと。
- 教え: 供給は実需に連動させつつ、変動を吸収する平準化と備えを設計する。効率と耐性の釣り合いを明示する。
- 出典: https://www.issoh.co.jp/column/details/9692/

### 62. 段取りの標準化と引き継ぎ（Standardizing Setup Know-How）
- 内容: 熟練者の頭の中にある段取りを、写真・作業順・注意点・確認時点として残し、他の人も再現できる標準に変える。手戻りの多い一工程から小さく始め、実行結果で標準を育てる。
- 核心: 標準は守らせるための書類ではなく、現場が迷わず進むための道具である。失敗の型は、最初から完璧な手順書を作ろうとして、現場の実態から離れること。
- 教え: 手順は実績のある一事例から文書化し、使うたびに直す。属人化した判断は確認項目へ変換する。
- 出典: https://www.g-f-consulting.com/dandorihatibu/

### 63. シングル段取りと外段取り化（SMED / Single-Minute Exchange of Die）
- 内容: 新郷重夫が体系化した段取り替えの短縮手法である。設備を止めないとできない「内段取り」と、動かしたままできる「外段取り」を分け、内段取りを外段取りへ移したうえで、残る作業も短縮する。10分未満（分単位で一桁）の段取り替えを目標とする。
- 核心: 切り替えが重いとまとめ作りが合理的になり、在庫と待ちが増える。失敗の型は、切り替え時間を固定の前提とみなし、まとめる量の調整だけで対処すること。
- 教え: リリースや環境切り替えでは、停止中にしかできない作業と事前にできる作業を分ける。切り替えを軽くしてから、一度に扱う量を小さくする。
- 出典: https://en.wikipedia.org/wiki/One-Touch_Exchange_of_Die

## 12. 新しい言語の設計資料（2026年）

### 64. 範囲検査を全部消したら何%速くなるか（Goose: What the Remaining Checks Cost）
- 内容: C に翻訳される新しい言語 Goose の設計資料は、残っている実行時の検査を全部「起こらない」と仮定してベンチマークを作り直し、消す価値の上限を測った。中央値は、片方のコンパイラーで0%、もう片方では2%遅くなった。
- 核心: 時間がかかっていたのは検査ではなく、コンパイラーに伝わっていない事実（2つの配列が重ならないこと）だった。それを伝えると、ある処理は1.8〜1.9倍になった。
- 教え: ある種類の改善に取りかかる前に、それが全部うまくいった場合を雑に作って測る。上限が小さければ、始めない。
- 出典: https://github.com/aardappel/goose/blob/master/docs/design/llm_frontier.md

### 65. ポインタを短い番号に、部品を1列に（Goose: Compact Layouts）
- 内容: Goose はヒープを持たず、文字列や可変長の記録を、ポインタなしで1つの続いた領域に並べる。つなぐときは、8バイトのアドレスの代わりに、1〜4バイトの差を使う。README の例では、1件の注文が C++ の160バイト・確保1回から、29バイト・確保0回になる。
- 核心: 速さの多くは計算ではなく、仕事1つあたりに触るバイト数で決まる。効果は、小さな部品が多いデータほど大きい。数字だけが並ぶ配列では、差が出ないと作者も書いている。
- 教え: 節や記録を1つの配列に並べ、ポインタを u32 の番号にする。もともと平らな配列は、効かないことを確かめる比べ相手にする。
- 出典: https://github.com/aardappel/goose

### 66. 間違った証明でも壊れない検査だけを消す（Una: Eliding Proven Checks）
- 内容: 検証を中心にした言語 Una は、証明できた実行時の検査をリリース用のビルドから消す。ただし消すのは、証明が誤っていても値がおかしくなるだけで済む検査に限る。メモリーの範囲、ゼロでの割り算、資源の上限の検査は、証明があっても残す。
- 核心: 消した検査は1つずつ記録する。必要な検査の一覧が、残っている検査と消した検査を合わせたものに一致しなければ、ビルドを失敗させる。検査を全部残したビルドも作れて、同じ答えになるかを比べる。
- 教え: 検査を消す前に「この判断が間違っていたら何が起きるか」を書く。範囲外の読み書きになるなら残す。消したものは数え、全部入りのビルドと答えを比べる。
- 出典: https://github.com/una-lang/una/blob/main/docs/adr/0112-eliding-the-checks-the-verifier-proves.md

### 67. 合格の記録は、書ける人なら偽造できる（Una: Authenticated Proof Cache）
- 内容: Una の証明のキャッシュは、最初は中身のハッシュで引くだけだった。フォルダーに書ける人なら「失敗」を「証明済み」に書き換えられると指摘された。生成するエージェント自身も、書ける側に入る。
- 核心: 利用者だけが持つ鍵で、記録に印（HMAC）を付けた。印が合わない記録は、エラーにせず、なかったものとして解き直す。鍵がなければ、キャッシュを使わない。
- 教え: ハッシュで分かるのは破損だけで、偽造は分からない。検査される側が合格の記録に書けるなら、記録を信用しないか、鍵で印を付ける。
- 出典: https://github.com/una-lang/una/blob/main/docs/adr/0064-authenticated-proof-cache.md

### 68. 守る規則を、実装と別のファイルに置く（Bend 2: LAWS.bend）
- 内容: Bend 2 では、アプリが破ってはいけない規則を LAWS.bend に書き、証明は別の PROOF.bend に置く。エージェントが実装を変えるたびに、コンパイラーが規則を全部確かめる。例は「残高の合計は必ず0」「並べ替えの結果は必ず昇順」など。
- 核心: 人が読むのは短い規則だけで済む。ただし、規則に書かなかったことは守られない。使ってみた人の報告では、証明できたのはプログラムのごく一部で、入出力や画面は外に残った。
- 教え: 必ず成り立つ性質を、答えの一覧とは別に、短い条件として書き出す。候補を作る側に、その条件を書き換えさせない。
- 出典: https://github.com/HigherOrderCO/Bend

### 69. 検査が実際に読んだものを記録する（bend-cache: Traced Reads）
- 内容: Bend 2 の道具 bend-cache は、1つの定義を検査している間に読んだ表の値を全部記録し、次に全部が同じなら検査を飛ばす。依存を人が書く必要がない。
- 核心: どのファイルを読み込んだかだけで決めると、読み込んでいないファイルの影響を見落とす、と作者は説明する。軽い検査は、記録を確かめるほうが高くつくので残さない。最後の判定は、キャッシュのない本体で行う。
- 教え: 依存の一覧は、人が書いたものより、実際に読んだ記録のほうが漏れにくい。軽い仕事はキャッシュしない。最後の1回は、キャッシュなしで確かめる。
- 出典: https://github.com/HigherOrderCO/Bend/tree/main/tools/bend-cache

### 70. 「証明した」と「試した」を別の言葉で報告する（Chelis: Graded Verdicts）
- 内容: 数値計算の言語 Chelis は、性質の確かめ方を、型、帰納法、自動証明、入力の抜き取りの順に試す。結果には方法の名前を付け、抜き取りで通っただけのものは、証明とは別の判定（fuzz_validated）にする。実数として証明したものも、浮動小数点の保証とは分けて表す。
- 核心: どれも「合格」とだけ書くと、弱い確かめ方が、強い確かめ方と同じに見える。
- 教え: 報告では、全部の入力で確かめた、決めた入力で試した、読んで判断した、を別の言葉で書く。
- 出典: https://cproof.substack.com/p/chelis-a-tensor-language-agents-can

### 71. 時間ではなく、触った回数に上限を置く（Chelis: Counted Guards）
- 内容: Chelis の性能の問題をまとめて調べた記録では、いちばん多い原因は「全体の表を、部品1つごとに写す」ことだった。1つの写しが、ある条件では作業の71%を占めた。混んだ機械だったので、時計の時間ではなく CPU 時間と命令の数で測り、入力を2倍ずつにして伸び方を見た。
- 核心: 直した後の見張りには、時間ではなく、写した数や訪ねた数を使うことを勧めている。回数は、機械が混んでいても変わらない。
- 教え: 入力を2倍にして、時間も2倍か、4倍かを見る。戻り止めの試験は、ミリ秒ではなく処理した件数に上限を置く。
- 出典: https://github.com/Chelis-Lang/chelis/blob/main/docs/investigations/performance_diagnosis_2026_10_16.md

### 72. 道具が証明できないからと、条件を狭めない（Vow: True Contracts）
- 内容: エージェント向けの言語 Vow の決まりでは、関数の条件に、検証の道具の都合を書いてはいけない。最大公約数の条件に「50以下」と足せば証明は通るが、それは道具の限界で、関数の性質ではない。
- 核心: 答えが2つの値の小さいほうであることを保証するには「どちらか以下」だけでは足りず、「どちらかと等しい」も要る。ゆるい条件は、間違った実装を通す。道具を強いものに替えても、条件を書き直さずに済むかで見分ける。
- 教え: 合格条件を、試せる範囲に合わせて狭めない。確かめられない部分は、条件を変えずに「未確認」と書く。
- 出典: https://github.com/vow-lang/vow/blob/main/AGENTS.md

### 73. 証明つきの高速化で分かったこと（Agentic Verified Optimization）
- 内容: エージェントが速い実装を書き、元の関数と全部の入力で等しいことの証明まで付ける研究。189個の関数のうち156個が速くなり、平均（幾何平均）は1.85倍だった。計測の入力は、書く側に見せない。
- 核心: 関数で1.86倍になっても、アプリ全体では1.12倍にとどまった。残りの時間は、入出力と、変えていないコードが占める。同じ実行ファイルどうしでも、約1.12倍の差が見えることがある、という先行研究も引いている。
- 教え: 同じプログラムを2つの名前で競わせ、機械の揺れを先に測る。揺れより小さい差は信じない。最後は、関数ではなく全体で測る。
- 出典: https://arxiv.org/pdf/2610.30188

### 74. 合格と打ち切りの線を、走らせる前に決める（zerolang: Preregistered Gates）
- 内容: zerolang（エージェントに機械語を直接書かせる道具）の評価の決まりは、課題・乱数の種・予算・比べる相手と、「合格」「打ち切り」の線を、走らせる前に Git に固定する。1つでも変えたら、結果の書き直しではなく、別の回として扱う。失敗した回は予算を使い切ったものとして数え、成功した回だけの平均は出さない。比べる相手は、正しいものの中でいちばん速いもの。なお、計測の仕組みと結果は、読んだ時点では公開されていない。
- 核心: 結果を見てから線を引くと、どんな結果でも「成功」と言える。
- 教え: 競わせる前に、目標・打ち切りの線・使ってよい回数を合格条件の横に書く。失敗と時間切れも数に入れて報告する。
- 出典: https://github.com/vercel-labs/zerolang/blob/main/docs/content/docs/benchmarks.mdx

### 75. 関係のない変更で、ループの置き場所がずれる（zerolang: Code Alignment）
- 内容: zerolang の手引きは、ファイルの前のほうを直しただけで、後ろのループの先頭が16・32・64バイトの区切りをまたぎ、速さが変わりうると注意している。作者が Apple M1 で同じ小さなループを6通りの位置に置くと、差は約1%だった。命令を読む幅が狭い CPU では、もっと大きくなりうるという。
- 核心: 小さな差は、書いた変更ではなく、置き場所の偶然かもしれない。
- 教え: 数%の勝ちは、同じプログラムどうしの競走と比べる。関係のない関数を足したり並べ替えたりしても勝ちが残るかを見て、残らなければ捨てる。
- 出典: https://github.com/vercel-labs/zerolang/blob/main/docs/content/docs/speed-up-hot-loop.mdx

### 76. 「確保しない」と宣言し、破れたら止める（Koka: fip）
- 内容: Koka では、関数に fip と書くと、「引数をほかの誰も使っていなければ、メモリを確保も解放もせず、スタックも一定」であることをコンパイラーが確かめる。たとえばリストを逆順にする関数は、要らなくなった節をその場で使い回すので、書き方は関数型のまま、上書きと同じ動きになる。
- 核心: 「確保していないはず」は、次の変更で静かに破れる。宣言して機械に見張らせれば、破れた時に分かる。
- 教え: 入力をもう誰も使わないなら、新しく作らずにその場で書き換える。確保をなくした関数には、確保の回数が0であることを数えるテストを付ける。
- 出典: https://github.com/koka-lang/koka/blob/master/samples/learn/fip.kk

### 77. 何を計算するかと、どの順で計算するかを分ける（Halide: Algorithm and Schedule）
- 内容: 画像処理の言語 Halide では、計算の中身（各画素の式）を1回だけ書き、並列・SIMD・タイル分割・計算する順番は、別の数行で指定する。教材は同じ処理を C でも書き、式があちこちに埋もれて読みにくく、直しにくくなることを見せる。スケジュールを自動で提案させることもでき、それを手直しの出発点にする。
- 核心: 速くする変更の多くは、答えではなく順番の変更である。混ぜて書くと、順番を1つ試すたびに答えを壊す危険がある。
- 教え: 1要素の計算を小さな関数にまとめ、参照実装と候補で同じものを使う。候補どうしは、回る順番・区切り・並列だけを変える。
- 出典: https://github.com/halide/Halide/blob/main/tutorial/lesson_05_scheduling_1.cpp

### 78. 切り替えの境目を、実データで決める（Futhark: Autotuned Thresholds）
- 内容: GPU 向けの言語 Futhark は、同じ処理から複数のコードを作り、実行時に入力の大きさを境目の値と比べて1つを選ぶ。境目には初期値があるが、futhark autotune が代表的なデータで何度も走らせて良い値を探し、別のファイルに書き出す。次からはそれが自動で使われる。
- 核心: どの大きさでも一番の方法は、ないことが多い。境目は機械とデータで動くので、勘で書いた数字は古くなる。
- 教え: 小さい入力と大きい入力で勝者が違ったら、両方残して大きさで切り替える。境目は測って決め、測り直すコマンドと一緒に1か所に置く。境目の前後はケースに入れる。
- 出典: https://github.com/diku-dk/futhark/blob/master/docs/performance.rst

### 79. 名前を変えただけなら、やり直さない（Unison: Content-Addressed Code）
- 内容: Unison は、関数を名前ではなく中身のハッシュで管理する。引数の名前は番号に、呼ぶ先はそのハッシュに置き換えてから計算するので、名前を変えてもハッシュは変わらず、呼ぶ先の中身が変われば必ず変わる。型の検査は1つの定義に1回で済み、入出力を使わない決定的なテストは、依存先が変わらない限り走らせ直さない。
- 核心: キャッシュの効き目は、答えに関係ない違いをキーからどれだけ除けるかで決まる。除きすぎれば、古い答えを返す。
- 教え: キーを作る前に、答えに影響しない違い（出力先、並び順、コメントなど）をそろえる。そろえる処理には、影響する違いまで消していないかの試験を付ける。迷ったらキーに残す。
- 出典: https://www.unison-lang.org/docs/the-big-idea/

### 80. 探すのは1回、確かめるのは毎回（Truss: Published Evidence）
- 内容: Truss では、部品の作者が「約束を守っている」証拠を package.proof として一緒に配る。使う側は証拠を探し直さず、合っているかだけを確かめる。README によれば、確かめるほうは作るより10倍ほど速くなりうる。同じ約束を守る部品は、呼ぶ側の証明をやり直さずに差し替えられる。テストでは、全部を走らせて全部通った時だけ、次回の比較の基準を置き換える。
- 核心: 探すのは高く、確かめるのは安い。この2つを分けると、探した結果を信用せずに使い回せる。
- 教え: 重い探索（並べ方、境目、圧縮の設定、割り当て）は先に済ませて結果を保存し、使う時は安い検査だけをする。検査に落ちたら、普通の方法に戻る。
- 出典: https://github.com/finiteloop/truss

## カテゴリ別索引

1. 障害報告書ポストモーテム
2. 有名論文（分散システム・DB・ML・暗号・ネットワーク・言語処理系）
3. RFCと標準化
4. デザインパターン集
5. 技術書の古典・有名エンジニアリングブログ・講演
6. ゲームデザイン
7. 建築・都市計画
8. 軍事・物流
9. 生物学
10. 経済学・市場設計
11. 職人・現場の段取り一般論

## 出典一覧

- https://fin1te.com/outages/aws-s3-2017
- https://aws.amazon.com/id/message/11201/
- https://aws.amazon.com/message/101925/
- https://aws.amazon.com/message/5467D2/
- https://aws.amazon.com/message/680587
- https://www.whoissleeping.com/articles/aws-us-east-1-outage-december-2021
- https://status.cloud.google.com/incidents/cFXPsFUnUELR8U2bQeGz
- https://gcpdown.com/outages/google-cloud-network-congestion-june-2019
- https://blog.cloudflare.com/post-mortem-on-cloudflare-control-plane-and-analytics-outage
- http://blog.cloudflare.com/post-mortem-the-ugly-the-bad-the-good#the-ugly
- https://blog.cloudflare.com/todays-outage-post-mortem-82515
- https://blog.cloudflare.com/cloudflare-outage-on-july-17-2020
- https://blog.cloudflare.com/cloudflare-outage-on-june-21-2022
- https://tuugu.dev/blog/cloudflare-regex-outage/
- https://dev.to/gabrielanhaia/cloudflares-november-2025-outage-a-feature-file-doubled-and-one-unwrap-panicked-6me
- https://postmortem.io/incidents/github--2018-10-21--october-21-post-incident-analysis/
- https://rca.gg/blog/facebook-outage-2021-bgp-dns
- https://techcrunch.com/2019/03/14/facebook-blames-a-misconfigured-server-for-yesterdays-outage/?source=techstories.org
- https://www.fastly.com/blog/summary-of-june-8-outage
- https://dev.to/axrisi/crowdstrike-outage-explained-21-fields-20-slots-85m-blue-screens-3g53
- https://azure.status.microsoft/status/history/?trackingId=PSM0-BQ8
- https://postmortem.io/incidents/gitlab--2017-01-31--database-outage-postmortem/
- https://www.atlassian.com/blog/it-teams/post-incident-review-april-2022-outage
- https://postmortem.io/incidents/slack--2021-01-04--aws-transit-gateway-overload/
- https://www.datadoghq.com/blog/2023-03-08-multiregion-infrastructure-connectivity-issue/
- https://www.darkreading.com/cloud/chaosdb-researchers-share-technical-details-of-azure-flaw
- http://research.google.com/archive/mapreduce.html
- https://research.google.com/archive/bigtable.html
- https://docs.riak.com/riak/kv/2.1.1/learn/dynamo.1.html
- https://research.google.com/pubs/archive/39966.pdf
- https://raft.github.io/raft.pdf
- https://lamport.org/pubs/paxos-simple.pdf
- http://research.google.com/archive/gfs.html
- https://upskill.trilochanprasad.com/paper-track/03-kafka/
- https://pdos.csail.mit.edu/6.824/papers/zookeeper.pdf
- https://static.usenix.org/events/osdi06/tech/full_papers/burrows/burrows_html/index.html
- https://pdos.csail.mit.edu/6.824/papers/memcache-fb.pdf
- https://cs.brown.edu/courses/csci2390/2019/readings/tao.pdf
- https://cse.buffalo.edu/~okennedy/courses/papers/cassandra.pdf
- https://www.cs.umb.edu/~poneil/lsmtree.pdf
- https://pages.cs.wisc.edu/~suman/courses/640/papers/stoica01sigcomm.pdf
- https://groups.csail.mit.edu/tds/papers/Gilbert/Brewer2.pdf
- http://lamport.azurewebsites.net/pubs/time-clocks.pdf
- https://www.cs.ucdavis.edu/~amenta/f15/pregel.pdf
- https://vldb.org/pvldb/vol3/R29.pdf
- https://15799.courses.cs.cmu.edu/fall2013/static/papers/nsdi_spark.pdf
- https://assets.content-delivery-one.com/previews/0JASo7BJPFwjhdRINHIe5q8TnxYkt9MxCCjns6rU.pdf
- https://www.seas.upenn.edu/~zives/03f/cis550/codd.pdf
- https://people.eecs.berkeley.edu/~brewer/cs262/Aries.pdf
- https://systeminternals.dev/sqlite/
- https://arxiv.org/html/1706.03762v4
- https://arxiv.org/abs/1810.04805
- https://computervisiononline.com/explains/alexnet-paper/
- https://ar5iv.labs.arxiv.org/html/1512.03385
- https://arxiv.org/pdf/1301.3781
- https://arxiv.org/pdf/1406.2661v1
- https://arxiv.org/pdf/1412.6980v7
- http://www.lamda.nju.edu.cn/IntroAI/PDF/alphago2016.pdf
- https://dn721904.ca.archive.org/0/items/about-my-bitcoin-whitepaper/bitcoin.pdf
- https://www.freehaven.net/anonbib/cache/tor-design.html
- https://ungovernable.tech/kb/signal-protocol/
- https://staff.fnwi.uva.nl/c.schaffner/courses/crypto/2011/DiffieHellman76.pdf
- https://eliladder.com/papers/rsa-digital-signatures-public-key/
- https://noferi.it/en/blog/tls-1-3-rfc-8446/
- https://quicwg.org/base-drafts/update-ci/rfc9000.txt
- https://blog.acolyer.org/2017/03/31/bbr-congestion-based-congestion-control/
- https://www.wireguard.com/papers/wireguard.pdf
- http://seahorn.github.io/papers/ebpf-pldi19.pdf
- https://cheatsheets.davidveksler.com/git-internals.html
- https://llvm.org/pubs/2004-01-30-CGO-LLVM.html
- https://codekairo.com/study-plans/javascript/how-v8-runs-your-code
- https://ftp.funet.fi/rfc/rfc9293.html
- https://www.rfc-editor.org/rfc/rfc768.txt
- https://www.rfc-editor.org/rfc/rfc8900.pdf
- https://learndns.org/learn/1-2-rfc-1034-1035/
- https://rfc-explained.com/en/9110
- https://safeguard.sh/resources/blog/http-1-1-explained-rfc-9110-and-rfc-9112-messages-and-security
- https://alivedise.github.io/backend-engineering-essentials/networking-fundamentals/http-as-a-substrate-for-new-protocols
- https://rfc-explained.com/en/5321
- https://www.rfc-editor.org/rfc/rfc6152.txt
- https://rfc.arq.pl/rfc8446.txt
- https://asonlinesvc.dev/wiki/oauth
- https://zipkit.dev/glossary/oauth-2-0/
- https://www.rfc-editor.org/rfc/rfc8725.pdf
- https://www.rfc-editor.org/rfc/rfc7662.txt
- https://www.rfc-editor.org/info/rfc9220/
- https://glossary.cloud/terms/grpc/
- https://codeloopback.dev/articles/grpc-and-protobuf
- https://www.rfc-editor.org/rfc/inline-errata/rfc3986.html
- https://www.rfc-editor.org/rfc/rfc6265.txt
- https://www.rfc-editor.org/rfc/rfc4344.txt
- https://talira.ai/standards
- https://www.rfc-editor.org/info/rfc8826/
- https://datatracker.ietf.org/doc/rfc2119/
- https://rfc-explained.com/en/1122
- https://www.rfc-editor.org/rfc/rfc9413.pdf
- https://www.rfc-editor.org/rfc/inline-errata/rfc5598.html
- https://www.rfc-editor.org/std-index/
- https://en.wikipedia.org/wiki/Design_Patterns:_Elements_of_Reusable_Object-Oriented_Software
- https://www.hillside.net/elements-of-reusable-object-oriented-software-book
- https://www.martinfowler.com/eaaCatalog/
- https://camel-docs-i18n.github.io/enterprise-integration-patterns.html
- https://programming.tamnd.com/enterprise-integration-patterns/
- https://microservices.io/patterns/microservices.html
- https://synchronium.github.io/software-architecture-wiki/concepts/stability-patterns.html
- https://learn.microsoft.com/da-dk/azure/well-architected/reliability/design-patterns
- https://www.stuartrobertson.online/articles/software-architecture/system-design-patterns/
- https://www.bobbyencoded.com/blog/2026/11/01/pattern-map-cloud-structure
- https://learn.microsoft.com/en-us/azure/well-architected/performance-efficiency/design-patterns
- https://cloudparts.dev/concepts/ddd/
- https://vault.nvz011.dev/system-design/glossary/domain-driven-design/
- https://bewiseapps.com/software-architecture-wise/data-architecture/cqrs-and-event-sourcing
- https://engineering-atlas.hogivano.dev/l/sd/hexagonal-architecture/
- https://www.geschichte-der-informatik.de/articles/fred_brooks_and_the_mythical_man-month/
- https://courses.cs.duke.edu/compsci408/fall25/readings/no_silver_bullet.pdf
- https://books.google.com/books/about/The_Pragmatic_Programmer.html?id=LhOlDwAAQBAJ
- https://searchworks.stanford.edu/view/13463707
- https://mitpressbookstore.mit.edu/book/9781449373320
- https://www.readpipe.org/posts/a3d6a096-df3f-4022-9b9c-08b25e3e3be2
- https://www.martinfowler.com/books/refactoring.html
- https://www.mycplus.com/resources/books/best-software-engineering-books/
- https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/6515/sicp.zip/sicp.html
- https://next.laranevans.com/topics/software-design/a-philosophy-of-software-design/
- https://www.halmurattahir.com/books/software-engineering-at-google
- https://pepla.co.za/blog/microservices-vs-monoliths-2026.html
- https://lumigo.io/blog/amazon-builders-library-in-focus-1-timeouts-retries-and-backoff-with-jitter/
- https://launchdarkly.com/blog/testing-in-production-the-netflix-way/
- https://www.bencode.io/posts/hackertalks/
- https://tinybrain.fans/hammock-driven-development.html
- https://cacm.acm.org/opinion/forum-5/
- https://firstmonday.org/ojs/index.php/fm/article/download/578/499?inline=1
- https://www.pgalmanack.com/essays/makers-schedule
- https://www.geschichte-der-informatik.de/articles/paul_graham_and_y_combinator/
- https://www.facul.dev/en/talks
- https://www.alldevblogs.com/blogs/debugging?page=9&sort=newest
- https://realPython.com/ref/software-engineering-glossary/characterization-test/
- https://www.huehnken.de/resources/books.html
- https://whennotesfly.com/concepts/principles-laws/conways-law-explained
- https://falcon.so/resources/game-design/flow-in-games
- https://gamedev-canon.alekseiprikhodko.com/m09-flow-difficulty.html
- https://getplaytests.dev/guides/game-tutorial-design
- https://appscale.blog/en/blog/onboarding-without-tutorials-level-design-teaching-2026
- https://hayao.dev/docs/codex/pattern-feedback-loops
- https://datafield.dev/video-game-design/part-02/chapter-08/
- https://en.wikipedia.org/wiki/MDA_framework
- https://mojolabs.nz/cheap-ways-to-make-your-game-feel-better-juice-feedback-and-sound/
- https://falcon.so/resources/game-design/juice
- https://www.gdgym.org/elements/334/view
- https://patternlanguage.f2n.co/about
- https://hub.cissychen.com/book-recommendations/city-dwelling-book28.en.html
- https://skillmd.com/skills/abhinavbwj/urban-design-foundations
- https://mainstreetindependent.com/papers/lynch-image-of-the-city
- https://www.dcaplanning.com.au/post/le-corbusier-s-radiant-city-concept-what-worked-and-what-went-wrong
- https://davidcharlesfox.com/le-corbusier-the-picasso-of-architecture-and-his-radiant-cities/
- https://www.studiomatrx.org/students/urban-design-and-planning/public-life-and-human-scale
- https://www.wbdg.org/article/resources/crime-prevention-environmental-design
- https://www.thirdcarriageage.com/2026/03/seeing-like-state-chapter-4.html
- https://patternlanguage.f2n.co/patterns
- https://assemblyhq.com/guides/how-we-think/ooda-loop
- https://en.wikipedia.org/wiki/Mission_command
- https://en.wikipedia.org/wiki/Auftragstaktik
- https://acoup.blog/2022/03/25/miscellanea-a-very-short-glossary-of-military-terminology/
- https://vectree.io/c/military-theory
- https://vectree.io/c/military-logistics-mathematics
- https://periplo.us/periplous-llc-blog/military-adaptation-and-commercial-opportunity
- https://battalionix.com/defense-in-depth-doctrine/
- https://stochology.org/02-friction-fog-and-the-illusion-of-the-plan.html
- https://www.armyupress.army.mil/Journals/Military-Review/English-Edition-Archives/March-April-2022/Jaksha/
- https://en.wikipedia.org/wiki/Selection_(evolution)
- https://biology2u.com/school/ch14/
- https://www.chathonu.com/learn/topic-anatomy-physiology-adaptive-immunity.html
- https://esoterica.vercel.app/read/synthesis/immunology-the-mechanism.md
- https://www.biomimetics.dev/pages/blog/ant-colony-optimization.html
- https://starforge-atelier.online/atlas/entries/ant-colony/
- https://neoledragon.ca/colony-and-quarantine
- https://learn.nerdative.com/biology/lesson/SYS_3/
- https://github.com/docxology/biology_textbook/blob/HEAD/docs/manuscript/unit_0/complex_adaptive_systems.md
- https://hub.cissychen.com/deep-reading/complexity-guided-tour-read75.en.html
- https://technav.ieee.org/topic/mechanism-design/
- https://abstractopedia.org/primes/incentive_compatibility/
- https://sigmasquared.co/education/mechanism-design
- https://www.nobelprize.org/uploads/2018/06/popular-economicsciences2012.pdf
- https://web.stanford.edu/~alroth/papers/GaleandShapley.revised.IJGT.pdf
- https://www.pearson.com/channels/microeconomics/study-guides/lecture-12-information-asymmetry-and-market-failure
- https://ai-blog.mikeorozco.dev/articles/principal-agent-problem-when-interests-diverge/
- https://drgarglearning.com/library/principles-of-economics/book/ch10
- https://ib.wyattau.com/economics/1-microeconomics/market-failure/
- https://unseel.com/economics/signaling-theory
- https://www.g-f-consulting.com/dandorihatibu/
- https://mirix.co.jp/column/interior-protection-guide/
- https://kyujin-crew.net/blog/detail.html&id=196
- https://yachiyo-sol.com/library/5s-towa/
- https://daydo.jp/media/5s-activities-at-toyota/
- https://shirasusolo.net/statistics/practical-qc/post-9789/
- https://shindanshilog.com/jit-kanban/
- https://www.issoh.co.jp/column/details/9692/
- https://www.sec.gov/Archives/edgar/data/1569391/000119312513401173/d613486dex101.htm
- https://postmortem.io/incidents/roblox--2022-01-20--return-to-service-oct-2021-outage/
- https://status.cloud.google.com/incidents/ow5i3PPK96RduMcb1SsW
- https://datatracker.ietf.org/doc/html/rfc7282?ref=upstract.com
- https://ftp.nic.funet.fi/index/RFC/rfc5218.txt.pdf
- https://www.rfc-editor.org/info/rfc9170/
- https://www.academia.edu/71493615/Big_Ball_of_Mud
- https://www.google.co.in/books/edition/Release_It_/gMlYEQAAQBAJ?sa=X&ved=2ahUKEwiErqS4r6uXAxVfRjABHczsMXgQiKUDegQIDRAE
- https://www.informit.com/store/continuous-delivery-reliable-software-releases-through-9780321601919
- https://bookpeople.com/book/9780321125217
- https://www.kirupa.com/build/choose_boring_technology.htm
- https://fenix.tecnico.ulisboa.pt/downloadFile/1126518382241329/Christopher_Alexander_A_city_is_not_a_tree.pdf
- https://assemblyhq.com/guides/how-we-think/pace-layering
- https://en.wikipedia.org/wiki/One-Touch_Exchange_of_Die
- https://github.com/aardappel/goose/blob/master/docs/design/llm_frontier.md
- https://github.com/aardappel/goose
- https://github.com/una-lang/una/blob/main/docs/adr/0112-eliding-the-checks-the-verifier-proves.md
- https://github.com/una-lang/una/blob/main/docs/adr/0064-authenticated-proof-cache.md
- https://github.com/HigherOrderCO/Bend
- https://github.com/HigherOrderCO/Bend/tree/main/tools/bend-cache
- https://cproof.substack.com/p/chelis-a-tensor-language-agents-can
- https://github.com/Chelis-Lang/chelis/blob/main/docs/investigations/performance_diagnosis_2026_10_16.md
- https://github.com/vow-lang/vow/blob/main/AGENTS.md
- https://arxiv.org/pdf/2610.30188
- https://github.com/vercel-labs/zerolang/blob/main/docs/content/docs/benchmarks.mdx
- https://github.com/vercel-labs/zerolang/blob/main/docs/content/docs/speed-up-hot-loop.mdx
- https://github.com/koka-lang/koka/blob/master/samples/learn/fip.kk
- https://github.com/halide/Halide/blob/main/tutorial/lesson_05_scheduling_1.cpp
- https://github.com/diku-dk/futhark/blob/master/docs/performance.rst
- https://www.unison-lang.org/docs/the-big-idea/
- https://github.com/finiteloop/truss
