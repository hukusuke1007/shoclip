import { hydrateRoot } from "react-dom/client";
import { Home, type HomeProps } from "./parts/Home";

const find = (id: string) => {
  const element = document.getElementById(id);
  if (!element) throw new Error(`#${id} がない`);
  return element;
};

// 書き出した HTML と同じ文を使う。ほかの言語の文は読み込まない。
const { locale, copy, texts }: HomeProps = JSON.parse(find("data").textContent);
hydrateRoot(find("root"), <Home locale={locale} copy={copy} texts={texts} />);
