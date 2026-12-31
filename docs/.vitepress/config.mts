import { defineConfig } from 'vitepress'

function sidebar(prefix: string, labels: Record<string, string>) {
  const p = prefix
  return [
    {
      text: labels.start,
      items: [
        { text: labels.gettingStarted, link: `${p}/getting-started` },
        { text: labels.installation, link: `${p}/installation` },
        { text: labels.docsIndex, link: `${p}/README` },
      ],
    },
    {
      text: labels.guides,
      items: [
        { text: labels.commands, link: `${p}/commands` },
        { text: labels.installLockfile, link: `${p}/install-and-lockfile` },
        { text: labels.dependencySources, link: `${p}/dependency-sources` },
        { text: labels.jsr, link: `${p}/jsr-and-url-imports` },
        { text: labels.peers, link: `${p}/peer-dependencies` },
        { text: labels.publishing, link: `${p}/publishing` },
        { text: labels.runner, link: `${p}/runner` },
        { text: labels.toolchain, link: `${p}/toolchain` },
        { text: labels.security, link: `${p}/security-and-diagnostics` },
        { text: labels.output, link: `${p}/cli-output` },
        { text: labels.compatibility, link: `${p}/compatibility` },
      ],
    },
    {
      text: labels.reference,
      items: [
        { text: labels.referenceOverview, link: `${p}/reference/` },
        { text: labels.packageJson, link: `${p}/reference/package-json` },
        { text: labels.npmrc, link: `${p}/reference/npmrc` },
        { text: labels.npmrcDetails, link: `${p}/npmrc` },
      ],
    },
    {
      text: labels.cliReference,
      items: [
        { text: labels.cliOverview, link: `${p}/reference/cli/` },
        { text: labels.dependencies, link: `${p}/reference/cli/dependencies` },
        { text: labels.execution, link: `${p}/reference/cli/execution` },
        { text: labels.inspection, link: `${p}/reference/cli/inspection` },
        { text: labels.publishingCli, link: `${p}/reference/cli/publishing` },
        { text: labels.maintenance, link: `${p}/reference/cli/maintenance` },
        { text: labels.cli, link: `${p}/cli` },
      ],
    },
    {
      text: labels.project,
      items: [
        { text: labels.architecture, link: `${p}/architecture` },
        { text: labels.benchmarks, link: `${p}/benchmarks` },
        { text: labels.development, link: `${p}/development` },
      ],
    },
  ]
}

const enLabels = {
  start: 'Getting started',
  gettingStarted: 'Overview',
  installation: 'Installation',
  commands: 'Common commands',
  cli: 'CLI options reference',
  docsIndex: 'Documentation index',
  guides: 'Guides',
  installLockfile: 'Install & lockfile',
  dependencySources: 'Workspaces & dependency sources',
  jsr: 'JSR & URL imports',
  peers: 'peerDependencies',
  publishing: 'Authentication & publishing',
  runner: 'Runner',
  toolchain: 'TypeScript toolchain',
  security: 'Security & diagnostics',
  output: 'Output & progress',
  compatibility: 'Compatibility & limitations',
  reference: 'Reference',
  referenceOverview: 'Reference overview',
  packageJson: 'package.json',
  npmrc: '.npmrc reference',
  npmrcDetails: '.npmrc configuration guide',
  cliReference: 'CLI reference',
  cliOverview: 'Command index',
  dependencies: 'Dependencies',
  execution: 'Scripts & execution',
  inspection: 'Inspection & diagnostics',
  publishingCli: 'Auth & publishing',
  maintenance: 'Maintenance',
  project: 'Project',
  architecture: 'How tnpm works',
  benchmarks: 'Benchmarks',
  development: 'Development',
}

const jaLabels = {
  start: 'はじめに',
  gettingStarted: '概要',
  installation: 'インストール',
  commands: 'よく使うコマンド',
  cli: 'CLI オプション一覧',
  docsIndex: 'ドキュメント一覧',
  guides: 'ガイド',
  installLockfile: 'インストールと lockfile',
  dependencySources: 'workspaces と依存ソース',
  jsr: 'JSR と URL import',
  peers: 'peerDependencies',
  publishing: '認証と公開',
  runner: 'ランナー',
  toolchain: 'TypeScript ツールチェーン',
  security: 'セキュリティと診断',
  output: '出力と進捗',
  compatibility: '対応範囲と制限',
  reference: 'リファレンス',
  referenceOverview: '概要',
  packageJson: 'package.json',
  npmrc: '.npmrc 項目一覧',
  npmrcDetails: '.npmrc の書き方',
  cliReference: 'コマンドリファレンス',
  cliOverview: 'コマンド索引',
  dependencies: '依存関係の操作',
  execution: 'スクリプトと実行',
  inspection: '調査と診断',
  publishingCli: '認証と公開',
  maintenance: '管理と保守',
  project: 'プロジェクト',
  architecture: 'tnpm の仕組み',
  benchmarks: 'ベンチマーク',
  development: '開発と検証',
}

export default defineConfig({
  title: 'tnpm',
  base: process.env.VITEPRESS_BASE || '/tnpm/',
  lastUpdated: true,
  locales: {
    root: {
      label: 'English',
      lang: 'en-US',
      description: 'Documentation for tnpm, a fast and simple package manager',
      themeConfig: {
        siteTitle: 'tnpm',
        nav: [
          { text: 'Guide', link: '/getting-started' },
          { text: 'Reference', link: '/reference/' },
          { text: 'Project', link: '/architecture' },
          { text: 'GitHub', link: 'https://github.com/taisan11/tnpm' },
        ],
        sidebar: sidebar('', enLabels),
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'Search docs', buttonAriaLabel: 'Search docs' },
              modal: {
                noResultsText: 'No results for',
                resetButtonTitle: 'Reset search',
                footer: { selectText: 'to select', navigateText: 'to navigate', closeText: 'to close' },
              },
            },
          },
        },
        outline: { level: [2, 3], label: 'On this page' },
        docFooter: { prev: 'Previous', next: 'Next' },
        lastUpdated: { text: 'Last updated' },
        editLink: { pattern: 'https://github.com/taisan11/tnpm/edit/main/docs/:path', text: 'Edit this page on GitHub' },
        socialLinks: [{ icon: 'github', link: 'https://github.com/taisan11/tnpm' }],
        footer: { message: 'tnpm prioritizes speed and simplicity over full npm compatibility.', copyright: 'Documentation for tnpm' },
      },
    },
    ja: {
      label: '日本語',
      lang: 'ja-JP',
      description: '高速でシンプルなパッケージマネージャー tnpm のドキュメント',
      themeConfig: {
        siteTitle: 'tnpm',
        nav: [
          { text: 'ガイド', link: '/ja/getting-started' },
          { text: 'リファレンス', link: '/ja/reference/' },
          { text: 'プロジェクト', link: '/ja/architecture' },
          { text: 'GitHub', link: 'https://github.com/taisan11/tnpm' },
        ],
        sidebar: sidebar('/ja', jaLabels),
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: 'ドキュメントを検索', buttonAriaLabel: 'ドキュメントを検索' },
              modal: {
                noResultsText: '検索結果なし:',
                resetButtonTitle: '検索をリセット',
                footer: { selectText: '選択', navigateText: '移動', closeText: '閉じる' },
              },
            },
          },
        },
        outline: { level: [2, 3], label: 'このページの目次' },
        docFooter: { prev: '前へ', next: '次へ' },
        lastUpdated: { text: '最終更新' },
        editLink: { pattern: 'https://github.com/taisan11/tnpm/edit/main/docs/:path', text: 'GitHub でこのページを編集' },
        socialLinks: [{ icon: 'github', link: 'https://github.com/taisan11/tnpm' }],
        footer: { message: 'tnpm は npm との完全互換を目指すものではありません。', copyright: 'Documentation for tnpm' },
      },
    },
  },
})
