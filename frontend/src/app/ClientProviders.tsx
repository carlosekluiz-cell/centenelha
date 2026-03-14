"use client";

import React from "react";
import { ThemeProvider } from "@/contexts/ThemeContext";
import { ReactQueryProvider } from "@/lib/reactQuery";
import { ErrorBoundary } from "@/components/feedback/ErrorBoundary";
import AppShell from "@/components/AppShell";

export default function ClientProviders({ children }: { children: React.ReactNode }) {
  return (
    <ErrorBoundary>
      <ReactQueryProvider>
        <ThemeProvider>
          <AppShell>{children}</AppShell>
        </ThemeProvider>
      </ReactQueryProvider>
    </ErrorBoundary>
  );
}
