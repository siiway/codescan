import { defineConfig } from 'vitepress'

const enNav = [
  { text: 'Guide', link: '/guide/installation' },
  { text: 'Rules', link: '/rules/' },
]

const enSidebar = [
  {
    text: 'Getting Started',
    items: [
      { text: 'Installation', link: '/guide/installation' },
      { text: 'Quick Start', link: '/guide/quickstart' },
    ],
  },
  {
    text: 'Configuration',
    items: [
      { text: 'Configuration File', link: '/guide/configuration' },
      { text: 'Suppression', link: '/guide/suppression' },
      { text: 'Custom Rules', link: '/guide/custom-rules' },
      { text: 'Output Formats', link: '/guide/output-formats' },
    ],
  },
  {
    text: 'Reference',
    items: [{ text: 'Built-in Rules', link: '/rules/' }],
  },
]

const zhNav = [
  { text: '指南', link: '/zh/guide/installation' },
  { text: '规则', link: '/zh/rules/' },
]

const zhSidebar = [
  {
    text: '入门',
    items: [
      { text: '安装', link: '/zh/guide/installation' },
      { text: '快速开始', link: '/zh/guide/quickstart' },
    ],
  },
  {
    text: '配置',
    items: [
      { text: '配置文件', link: '/zh/guide/configuration' },
      { text: '抑制规则', link: '/zh/guide/suppression' },
      { text: '自定义规则', link: '/zh/guide/custom-rules' },
      { text: '输出格式', link: '/zh/guide/output-formats' },
    ],
  },
  {
    text: '参考',
    items: [{ text: '内置规则', link: '/zh/rules/' }],
  },
]

export default defineConfig({
  title: 'codescan',
  description: 'Fast, configurable code security scanner',

  locales: {
    root: {
      label: 'English',
      lang: 'en-US',
      themeConfig: {
        nav: enNav,
        sidebar: { '/guide/': enSidebar, '/rules/': enSidebar },
      },
    },
    zh: {
      label: '中文',
      lang: 'zh-CN',
      link: '/zh/',
      themeConfig: {
        nav: zhNav,
        sidebar: { '/zh/guide/': zhSidebar, '/zh/rules/': zhSidebar },
        outlineTitle: '目录',
        darkModeSwitchLabel: '外观',
        sidebarMenuLabel: '菜单',
        returnToTopLabel: '返回顶部',
        langMenuLabel: '切换语言',
      },
    },
  },

  themeConfig: {
    logo: '/codescan.svg',
    socialLinks: [
      { icon: 'github', link: 'https://github.com/siiway/codescan' },
    ],
    search: { provider: 'local' },
  },

  head: [['link', { rel: 'icon', href: '/codescan.svg', type: 'image/svg+xml' }]],

  sitemap: { hostname: 'https://codescan.siiway.org' },
})
