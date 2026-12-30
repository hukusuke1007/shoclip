import { createContext, useContext } from "react";
import en from "../../../locales/en.json";

export type Texts = typeof en;

const TextsContext = createContext<Texts>(en);
export const TextsProvider = TextsContext.Provider;
export const useTexts = () => useContext(TextsContext);
