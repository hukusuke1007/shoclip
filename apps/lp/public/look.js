// 描く前に明るさを決めて、ちらつかせない。選ぶまでは OS に合わせる。
{
  const system = matchMedia("(prefers-color-scheme: dark)");
  const apply = () => {
    let look = null;
    try {
      look = localStorage.getItem("look");
    } catch {
      // 保存を禁じているブラウザーでは、いつも OS に合わせる。
    }
    document.documentElement.dataset.look = look ?? (system.matches ? "dark" : "light");
  };
  apply();
  system.addEventListener("change", apply);
}
