// @vitest-environment jsdom
import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { PushAdminService } from "../pushAdminService";

vi.mock("react-i18next", () => {
  const t = (key: string, options?: Record<string, unknown> | string) => {
    if (typeof options === "string") {
      return options;
    }
    let text = key;
    if (options) {
      for (const [name, value] of Object.entries(options)) {
        text = text.replaceAll(`{{${name}}}`, String(value));
      }
    }
    return text;
  };
  const i18n = { language: "en" };
  return { useTranslation: () => ({ t, i18n }) };
});

import { PushConsolePage } from "./PushConsolePage.tsx";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: ReturnType<typeof createRoot>;

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(async () => {
  await act(async () => {
    root.unmount();
  });
  host.remove();
  document.body.innerHTML = "";
});

function createService() {
  const updateEnvironment = vi.fn(async (_applicationId: string, environment: string, input: Record<string, unknown>) => ({
    environment: environment as "production",
    enabled: true,
    monthlyMessageQuota: String(input.monthlyMessageQuota ?? "0"),
    rateLimitPerMinute: String(input.rateLimitPerMinute ?? "0"),
    messageRetentionDays: String(input.messageRetentionDays ?? "0"),
    createdAt: "2027-01-02T00:00:00Z",
    updatedAt: "2027-01-02T00:00:00Z",
    version: "2",
  }));
  const service = {
    listApplications: vi.fn(async () => ({
      items: [
        {
          applicationId: "app_1",
          appKey: "pk_demo",
          name: "Demo App",
          description: "",
          enabled: true,
          createdAt: "2027-01-02T00:00:00Z",
          updatedAt: "2027-01-02T00:00:00Z",
          version: "0",
        },
      ],
      page: 1,
      pageSize: 50,
      totalItems: 1,
      totalPages: 1,
      hasMore: false,
    })),
    listEnvironments: vi.fn(async () => [
      {
        environment: "production" as const,
        enabled: true,
        monthlyMessageQuota: "10000",
        rateLimitPerMinute: "600",
        messageRetentionDays: "30",
        createdAt: "2027-01-02T00:00:00Z",
        updatedAt: "2027-01-02T00:00:00Z",
        version: "1",
      },
    ]),
    getDashboard: vi.fn(async () => ({
      rangeDays: 30,
      from: "2027-01-01T00:00:00Z",
      to: "2027-01-31T00:00:00Z",
      totalMessages: "120",
      sentMessages: "118",
      partialMessages: "1",
      failedMessages: "1",
      totalDeliveries: "240",
      deliveredDeliveries: "230",
      failedDeliveries: "10",
      successRate: 0.958,
      byProvider: [],
      byPlatform: [],
      byStatus: [],
      recentFailures: [],
    })),
    getUsage: vi.fn(async () => ({
      period: "2027-01",
      accepted: "120",
      sent: "118",
      delivered: "230",
      failed: "10",
      opened: "90",
    })),
    updateEnvironment,
    listProviderAccounts: vi.fn(async () => [
      {
        providerAccountId: "provider_1",
        provider: "fcm",
        name: "Android prod",
        config: {},
        hasSecret: true,
        enabled: true,
        isDefault: true,
        createdAt: "2027-01-02T00:00:00Z",
        updatedAt: "2027-01-02T00:00:00Z",
        version: "0",
      },
    ]),
    listDevices: vi.fn(async () => [
      {
        endpointId: "endpoint_1",
        externalUserId: "user:42",
        deviceKey: "device-1",
        platform: "ios",
        deviceType: "phone",
        provider: "apns",
        enabled: true,
        optIn: true,
        status: "active" as const,
        topics: ["orders"],
        createdAt: "2027-01-02T00:00:00Z",
        updatedAt: "2027-01-02T00:00:00Z",
      },
    ]),
    unregisterDevice: vi.fn(),
    listCredentials: vi.fn(async () => [
      {
        credentialId: "cred_1",
        name: "order-service",
        kind: "server" as const,
        keyPrefix: "pushsk_demo",
        scopes: ["push.send", "push.read"],
        status: "active" as const,
        createdAt: "2027-01-02T00:00:00Z",
      },
    ]),
    createCredential: vi.fn(),
    revokeCredential: vi.fn(),
    rotateCredential: vi.fn(),
    listTemplates: vi.fn(async () => [
      {
        templateId: "template_1",
        templateCode: "order_paid",
        name: "Order paid",
        titleTemplate: "Order {{id}} paid",
        bodyTemplate: "Amount {{amount}}",
        defaultOptions: {},
        status: "active" as const,
        createdAt: "2027-01-02T00:00:00Z",
        updatedAt: "2027-01-02T00:00:00Z",
        version: "0",
      },
    ]),
    listProviders: vi.fn(async () => []),
    createApplication: vi.fn(),
    createProviderAccount: vi.fn(),
    updateProviderAccount: vi.fn(),
    deleteProviderAccount: vi.fn(),
    createTemplate: vi.fn(),
    updateTemplate: vi.fn(),
    deleteTemplate: vi.fn(),
    sendMessage: vi.fn(),
    listMessages: vi.fn(async () => ({
      items: [
        {
          messageId: "msg_1",
          messageKey: "push_1",
          title: "Order paid",
          data: {},
          options: {},
          target: { type: "user" as const, value: "user:1" },
          status: "sent" as const,
          totalCount: "2",
          sentCount: "2",
          deliveredCount: "2",
          failedCount: "0",
          openedCount: "0",
          createdBy: "operator",
          createdAt: "2027-01-02T00:00:00Z",
          updatedAt: "2027-01-02T00:00:00Z",
          version: "0",
          idempotencyKey: "idem-12345678",
        },
      ],
      page: 1,
      pageSize: 20,
      totalItems: 1,
      totalPages: 1,
      hasMore: false,
    })),
  } as unknown as PushAdminService;
  return { service, updateEnvironment };
}

async function render(service: PushAdminService) {
  await act(async () => {
    root.render(createElement(PushConsolePage, { service }));
  });
  await act(async () => {
    await Promise.resolve();
  });
}

describe("push console page", () => {
  it("loads applications, environment health, provider accounts and messages", async () => {
    const { service } = createService();
    await render(service);

    expect(host.textContent).toContain("Demo App");
    expect(host.textContent).toContain("120");
    expect(host.textContent).toContain("95.8%");
    expect(host.textContent).toContain("fcm · Android prod");
    expect(host.textContent).toContain("Order paid");
    expect(host.textContent).toContain("2 / 2");
  });

  it("submits environment quota, rate limit and retention as int64 strings", async () => {
    const { service, updateEnvironment } = createService();
    await render(service);

    const inputs = Array.from(host.querySelectorAll<HTMLInputElement>("input[type=number]"));
    expect(inputs).toHaveLength(3);
    await act(async () => {
      for (const [index, value] of ["5000", "300", "90"].entries()) {
        const setter = Object.getOwnPropertyDescriptor(
          HTMLInputElement.prototype,
          "value",
        )?.set;
        setter?.call(inputs[index], value);
        inputs[index].dispatchEvent(new Event("input", { bubbles: true }));
      }
    });
    const save = Array.from(host.querySelectorAll("button")).find((button) =>
      button.textContent?.includes("admin.notify.common.save"),
    );
    expect(save).toBeDefined();
    await act(async () => {
      save!.click();
    });

    expect(updateEnvironment).toHaveBeenCalledWith(
      "app_1",
      "production",
      expect.objectContaining({
        monthlyMessageQuota: "5000",
        rateLimitPerMinute: "300",
        messageRetentionDays: "90",
        expectedVersion: "1",
      }),
    );
  });
});
