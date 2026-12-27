import { antfu } from "@antfu/eslint-config";

export default antfu({
  vue: true,
  typescript: true,
  formatters: true,

  stylistic: {
    semi: true,
    quotes: "double",
  },
});
