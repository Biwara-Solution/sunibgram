import js from '@eslint/js';
import { defineConfig } from 'eslint/config';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import ts from 'typescript-eslint';

export default defineConfig(
  { ignores: ['.svelte-kit/', 'build/', 'node_modules/'] },
  js.configs.recommended,
  ts.configs.recommended,
  svelte.configs.recommended,
  { languageOptions: { globals: { ...globals.browser, ...globals.node } } },
  { files: ['**/*.svelte', '**/*.svelte.ts'], languageOptions: { parserOptions: { parser: ts.parser } } },
  {
    rules: {
      // TypeScript knows the names.
      'no-undef': 'off',
      // The site always lives at the root of its address.
      'svelte/no-navigation-without-resolve': 'off',
      // It cannot tell a map that is made and read in one go from one that is kept.
      'svelte/prefer-svelte-reactivity': 'off',
    },
  },
);
