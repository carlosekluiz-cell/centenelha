"use client";

import React, { createContext, useContext, useState, useEffect, useCallback } from "react";

type Theme = "light" | "dark" | "system";

interface ThemeContextType {
  theme: Theme;
  effectiveTheme: "light" | "dark";
  setTheme: (t: Theme) => void;
  toggleTheme: () => void;
}

const ThemeContext = createContext<ThemeContextType>({
  theme: "light",
  effectiveTheme: "light",
  setTheme: () => {},
  toggleTheme: () => {},
});

export function useTheme() {
  return useContext(ThemeContext);
}

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const [theme, setThemeState] = useState<Theme>("light");
  const [effectiveTheme, setEffectiveTheme] = useState<"light" | "dark">("light");

  const applyTheme = useCallback((t: Theme) => {
    let effective: "light" | "dark" = "light";
    if (t === "dark") effective = "dark";
    else if (t === "system") {
      effective = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
    }
    setEffectiveTheme(effective);
    document.documentElement.classList.toggle("dark", effective === "dark");
  }, []);

  useEffect(() => {
    const saved = localStorage.getItem("centelha-theme") as Theme | null;
    if (saved) {
      setThemeState(saved);
      applyTheme(saved);
    }
  }, [applyTheme]);

  const setTheme = (t: Theme) => {
    setThemeState(t);
    localStorage.setItem("centelha-theme", t);
    applyTheme(t);
  };

  const toggleTheme = () => {
    setTheme(effectiveTheme === "light" ? "dark" : "light");
  };

  return (
    <ThemeContext.Provider value={{ theme, effectiveTheme, setTheme, toggleTheme }}>
      {children}
    </ThemeContext.Provider>
  );
}
