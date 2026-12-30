import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./app.css";
import { App } from "./App";

// Rust 側への頼みごとは、この Mac の中で済む。通信の状態を待たず、失敗してもひとりでに頼み直さない。
const requests = new QueryClient({
  defaultOptions: {
    queries: { networkMode: "always", retry: false, staleTime: Infinity },
    mutations: { networkMode: "always" },
  },
});

const root = document.getElementById("root");
if (!root) throw new Error("index.html に #root がない");
createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={requests}>
      <App page={location.hash} />
    </QueryClientProvider>
  </StrictMode>,
);
