import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'tnpm',
  base: process.env.VITEPRESS_BASE || '/tnpm/',
  lastUpdated: true,
  locales: {
    root: {
      label: 'English',
      lang: 'en-US',
      description: 'Official documentation for tnpm, a Rust-based package manager',
      themeConfig: {
        logo: undefined,
        siteTitle: 'tnpm',
        nav: [
          { text: 'GitHub', link: 'https://github.com/taisan11/tnpm' },
        ],
        outline: { level: [2, 3], label: 'On this page' },
        docFooter: { prev: 'Previous', next: 'Next' },
        lastUpdated: { text: 'Last updated' },
        editLink: { pattern: 'https://github.com/taisan11/tnpm/edit/main/docs/:path', text: 'Edit this page on GitHub' },
        socialLinks: [{ icon: 'github', link: 'https://github.com/taisan11/tnpm' }],
        footer: { message: 'tnpm does not aim for full compatibility with npm.', copyright: 'Documentation for tnpm' },
      },
    },
    ja: {
      label: '日本語',
      lang: 'ja-JP',
      description: 'Rust 製パッケージマネージャー tnpm の公式ドキュメント',
      themeConfig: {
        logo: undefined,
        siteTitle: 'tnpm',
        nav: [
          { text: 'GitHub', link: 'https://github.com/taisan11/tnpm' },
        ],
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
