"use client";

import React, { useState, useEffect } from "react";
import { usePathname } from "next/navigation";
import Sidebar from "./Sidebar";
import Header from "./layout/Header";
import { classNames } from "@/lib/format";

export default function AppShell({ children }: { children: React.ReactNode }) {
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [showMobileMenu, setShowMobileMenu] = useState(false);
  const pathname = usePathname();

  useEffect(() => {
    setShowMobileMenu(false);
  }, [pathname]);

  useEffect(() => {
    const handleResize = () => {
      if (window.innerWidth < 1024) setSidebarCollapsed(true);
    };
    handleResize();
    window.addEventListener("resize", handleResize);
    return () => window.removeEventListener("resize", handleResize);
  }, []);

  return (
    <div className="min-h-screen bg-background flex flex-col">
      {/* Sidebar - Desktop */}
      <div className="hidden lg:block">
        <Sidebar collapsed={sidebarCollapsed} onToggle={() => setSidebarCollapsed(!sidebarCollapsed)} />
      </div>

      {/* Main content area */}
      <div
        className={classNames(
          "flex flex-col flex-1 transition-all duration-200",
          "lg:ml-[16rem]",
          sidebarCollapsed && "lg:ml-16"
        )}
      >
        {/* Header */}
        <div
          className="lg:fixed lg:top-0 lg:right-0 lg:z-30 lg:transition-all lg:duration-200"
          style={{ left: sidebarCollapsed ? "4rem" : "16rem" }}
        >
          <Header onMobileMenuToggle={() => setShowMobileMenu(!showMobileMenu)} showMobileMenu={showMobileMenu} />
        </div>

        {/* Mobile menu overlay */}
        {showMobileMenu && (
          <>
            <div className="fixed inset-0 bg-black/50 z-40 lg:hidden" onClick={() => setShowMobileMenu(false)} />
            <div className="fixed left-0 top-0 h-full w-64 z-50 lg:hidden">
              <Sidebar collapsed={false} onToggle={() => {}} />
            </div>
          </>
        )}

        {/* Main content */}
        <main className="flex-1 pt-16">
          <div className="p-4 sm:p-6 lg:p-8">{children}</div>
        </main>
      </div>
    </div>
  );
}
