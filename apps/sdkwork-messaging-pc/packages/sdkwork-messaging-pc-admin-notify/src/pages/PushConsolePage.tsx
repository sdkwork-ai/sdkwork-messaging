import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { AlertTriangle, CheckCircle2, Plus, RefreshCcw, Send, Smartphone } from "lucide-react";

import {
  ErrorState,
  Field,
  LoadingState,
  PageHeader,
  PrimaryButton,
  SecondaryButton,
  SelectInput,
  TextAreaInput,
  TextInput,
  ToggleInput,
} from "../components/form";
import { PageErrorBoundary } from "../components/page-error-boundary";
import { isConflictError } from "../notifyAdminService";
import {
  defaultPushAdminService,
  type MessagingPushProviderAccount,
  type PushAdminService,
} from "../pushAdminService";
import type {
  MessagingPushApplication,
  MessagingPushCredential,
  MessagingPushDashboard,
  MessagingPushEndpoint,
  MessagingPushEnvironment,
  MessagingPushMessage,
  MessagingPushProviderCatalogItem,
  MessagingPushTemplate,
  MessagingPushUsage,
} from "@sdkwork/messaging-pc-core";

export interface SdkworkMessagingPushConsolePageProps {
  service?: PushAdminService;
}

const CARD_CLASS =
  "rounded-xl border border-slate-200 bg-white shadow-sm dark:border-white/10 dark:bg-[#1a1a1a]";

const ENVIRONMENTS = ["development", "test", "production"] as const;

interface LimitForm {
  monthlyMessageQuota: string;
  rateLimitPerMinute: string;
  messageRetentionDays: string;
}

const EMPTY_LIMITS: LimitForm = {
  monthlyMessageQuota: "0",
  rateLimitPerMinute: "0",
  messageRetentionDays: "0",
};

function limitsFromEnvironment(environment: MessagingPushEnvironment | null): LimitForm {
  if (!environment) {
    return EMPTY_LIMITS;
  }
  return {
    monthlyMessageQuota: environment.monthlyMessageQuota,
    rateLimitPerMinute: environment.rateLimitPerMinute,
    messageRetentionDays: environment.messageRetentionDays,
  };
}

export function PushConsolePage({ service }: SdkworkMessagingPushConsolePageProps) {
  const { t } = useTranslation();
  const admin = service ?? defaultPushAdminService;

  const [applications, setApplications] = useState<MessagingPushApplication[]>([]);
  const [applicationId, setApplicationId] = useState("");
  const [environments, setEnvironments] = useState<MessagingPushEnvironment[]>([]);
  const [environmentName, setEnvironmentName] = useState<string>("production");
  const [dashboard, setDashboard] = useState<MessagingPushDashboard | null>(null);
  const [usage, setUsage] = useState<MessagingPushUsage | null>(null);
  const [accounts, setAccounts] = useState<MessagingPushProviderAccount[]>([]);
  const [devices, setDevices] = useState<MessagingPushEndpoint[]>([]);
  const [credentials, setCredentials] = useState<MessagingPushCredential[]>([]);
  const [templates, setTemplates] = useState<MessagingPushTemplate[]>([]);
  const [newCredentialName, setNewCredentialName] = useState("");
  const [issuedKey, setIssuedKey] = useState<string | null>(null);
  const [messages, setMessages] = useState<MessagingPushMessage[]>([]);
  const [templateCode, setTemplateCode] = useState("");
  const [templateName, setTemplateName] = useState("");
  const [templateTitle, setTemplateTitle] = useState("");
  const [templateBody, setTemplateBody] = useState("");
  const [templateStatus, setTemplateStatus] = useState<"draft" | "active" | "disabled">("active");
  const [editingTemplate, setEditingTemplate] = useState<MessagingPushTemplate | null>(null);
  const [previewValues, setPreviewValues] = useState<Record<string, string>>({});
  const [testTargetType, setTestTargetType] = useState("user");
  const [testTargetValue, setTestTargetValue] = useState("");

  const templateVariables = useMemo(() => {
    const names = new Set<string>();
    for (const source of [templateTitle, templateBody]) {
      for (const match of source.matchAll(/\{\{\s*([^{}\s]+)\s*\}\}/g)) {
        names.add(match[1]);
      }
    }
    return Array.from(names);
  }, [templateTitle, templateBody]);

  const renderTemplatePreview = (source: string) =>
    source.replace(/\{\{\s*([^{}\s]+)\s*\}\}/g, (_match, name: string) => {
      const value = previewValues[name]?.trim();
      return value ? value : `{{${name}}}`;
    });
  const [limits, setLimits] = useState<LimitForm>(EMPTY_LIMITS);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  const [panel, setPanel] = useState<"none" | "application" | "provider" | "message">("none");
  const [busy, setBusy] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const [providers, setProviders] = useState<MessagingPushProviderCatalogItem[]>([]);
  const [newAppName, setNewAppName] = useState("");
  const [newAppDescription, setNewAppDescription] = useState("");
  const [providerCode, setProviderCode] = useState("");
  const [providerAccountName, setProviderAccountName] = useState("");
  const [providerConfig, setProviderConfig] = useState("{}");
  const [providerSecret, setProviderSecret] = useState("{}");
  const [providerDefault, setProviderDefault] = useState(false);
  const [editingProvider, setEditingProvider] = useState<MessagingPushProviderAccount | null>(null);
  const [sendTitle, setSendTitle] = useState("");
  const [sendBody, setSendBody] = useState("");
  const [sendTargetType, setSendTargetType] = useState("user");
  const [sendTargetValue, setSendTargetValue] = useState("");

  const selectedEnvironment =
    environments.find((item) => item.environment === environmentName) ?? null;

  const loadApplications = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const page = await admin.listApplications({ page: 1, pageSize: 50 });
      setApplications(page.items);
      setApplicationId((current) => {
        if (current && page.items.some((item) => item.applicationId === current)) {
          return current;
        }
        return page.items[0]?.applicationId ?? "";
      });
    } catch {
      setError(t("admin.notify.common.loadFailed"));
    } finally {
      setLoading(false);
    }
  }, [admin, t]);

  useEffect(() => {
    void loadApplications();
  }, [loadApplications]);

  useEffect(() => {
    if (!applicationId) {
      setEnvironments([]);
      return;
    }
    let active = true;
    void admin
      .listEnvironments(applicationId)
      .then((items) => {
        if (!active) {
          return;
        }
        setEnvironments(items);
        setEnvironmentName((current) => {
          if (items.some((item) => item.environment === current)) {
            return current;
          }
          return (
            items.find((item) => item.environment === "production")?.environment ??
            items[0]?.environment ??
            "production"
          );
        });
      })
      .catch(() => {
        if (active) {
          setEnvironments([]);
          setError(t("admin.notify.common.loadFailed"));
        }
      });
    return () => {
      active = false;
    };
  }, [admin, applicationId, t]);

  const loadEnvironmentData = useCallback(async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    setError(null);
    try {
      const [
        nextDashboard,
        nextUsage,
        nextAccounts,
        nextDevices,
        nextCredentials,
        nextTemplates,
        nextMessages,
      ] = await Promise.all([
        admin.getDashboard(applicationId, environmentName, 30),
        admin.getUsage(applicationId, environmentName),
        admin.listProviderAccounts(applicationId, environmentName),
        admin.listDevices(applicationId, environmentName),
        admin.listCredentials(applicationId, environmentName),
        admin.listTemplates(applicationId, environmentName),
        admin.listMessages(applicationId, environmentName, { page: 1, pageSize: 20 }),
      ]);
      setDashboard(nextDashboard);
      setUsage(nextUsage);
      setAccounts(nextAccounts);
      setDevices(nextDevices);
      setCredentials(nextCredentials);
      setTemplates(nextTemplates);
      setMessages(nextMessages.items);
    } catch {
      setError(t("admin.notify.common.loadFailed"));
    }
  }, [admin, applicationId, environmentName, t]);

  useEffect(() => {
    void loadEnvironmentData();
  }, [loadEnvironmentData]);

  const resetAction = () => {
    setActionError(null);
    setNotice(null);
  };

  const resetProviderForm = () => {
    setEditingProvider(null);
    setProviderCode("");
    setProviderAccountName("");
    setProviderConfig("{}");
    setProviderSecret("{}");
    setProviderDefault(false);
  };

  const openProviderForm = async () => {
    resetAction();
    if (panel === "provider" && !editingProvider) {
      setPanel("none");
      resetProviderForm();
      return;
    }
    resetProviderForm();
    setProviderSecret("");
    setPanel("provider");
    if (providers.length > 0) {
      setProviderCode(providers[0]?.code ?? "");
      return;
    }
    try {
      const items = await admin.listProviders();
      setProviders(items);
      setProviderCode(items[0]?.code ?? "");
    } catch {
      setActionError(t("admin.notify.common.loadFailed"));
    }
  };

  const startEditProvider = async (account: MessagingPushProviderAccount) => {
    resetAction();
    if (providers.length === 0) {
      try {
        const items = await admin.listProviders();
        setProviders(items);
      } catch {
        setActionError(t("admin.notify.common.loadFailed"));
        return;
      }
    }
    setEditingProvider(account);
    setProviderCode(account.provider);
    setProviderAccountName(account.name);
    setProviderConfig(JSON.stringify(account.config ?? {}, null, 2));
    setProviderSecret("");
    setProviderDefault(account.isDefault);
    setPanel("provider");
  };

  const submitApplication = async () => {
    const name = newAppName.trim();
    if (!name) {
      setActionError(t("admin.notify.push.form.nameRequired", "Application name is required."));
      return;
    }
    setBusy(true);
    setActionError(null);
    try {
      const created = await admin.createApplication({
        name,
        description: newAppDescription.trim() || undefined,
      });
      setNewAppName("");
      setNewAppDescription("");
      setPanel("none");
      setNotice(t("admin.notify.common.saved"));
      await loadApplications();
      setApplicationId(created.applicationId);
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const submitProviderAccount = async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    if (!providerCode || !providerAccountName.trim()) {
      setActionError(
        t("admin.notify.push.form.providerRequired", "Select a provider and enter an account name."),
      );
      return;
    }
    let config: Record<string, unknown>;
    let secret: Record<string, unknown> | undefined;
    try {
      config = JSON.parse(providerConfig || "{}") as Record<string, unknown>;
      if (!editingProvider || providerSecret.trim() !== "") {
        secret = JSON.parse(providerSecret || "{}") as Record<string, unknown>;
      }
    } catch {
      setActionError(t("admin.notify.push.form.invalidJson", "Config and secret must be valid JSON objects."));
      return;
    }
    setBusy(true);
    setActionError(null);
    try {
      if (editingProvider) {
        await admin.updateProviderAccount(
          applicationId,
          environmentName,
          editingProvider.providerAccountId,
          {
            name: providerAccountName.trim(),
            config,
            ...(secret ? { secret } : {}),
            enabled: editingProvider.enabled,
            isDefault: providerDefault,
            expectedVersion: editingProvider.version,
          },
        );
      } else {
        await admin.createProviderAccount(applicationId, environmentName, {
          provider: providerCode,
          name: providerAccountName.trim(),
          config,
          secret: secret ?? {},
          enabled: true,
          isDefault: providerDefault,
        });
      }
      resetProviderForm();
      setPanel("none");
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch (caught) {
      setActionError(
        isConflictError(caught)
          ? t("admin.notify.common.conflict")
          : t("admin.notify.common.saveFailed"),
      );
    } finally {
      setBusy(false);
    }
  };

  const toggleProviderAccount = async (account: MessagingPushProviderAccount) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      await admin.updateProviderAccount(applicationId, environmentName, account.providerAccountId, {
        name: account.name,
        config: account.config,
        enabled: !account.enabled,
        isDefault: account.isDefault,
        expectedVersion: account.version,
      });
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const removeProviderAccount = async (account: MessagingPushProviderAccount) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      await admin.deleteProviderAccount(applicationId, environmentName, account.providerAccountId);
      setNotice(t("admin.notify.common.deleted"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const resetTemplateForm = () => {
    setEditingTemplate(null);
    setTemplateCode("");
    setTemplateName("");
    setTemplateTitle("");
    setTemplateBody("");
    setTemplateStatus("active");
    setPreviewValues({});
  };

  const startEditTemplate = (template: MessagingPushTemplate) => {
    resetAction();
    setEditingTemplate(template);
    setTemplateCode(template.templateCode);
    setTemplateName(template.name);
    setTemplateTitle(template.titleTemplate ?? "");
    setTemplateBody(template.bodyTemplate ?? "");
    setTemplateStatus(template.status);
    setPreviewValues({});
  };

  const submitTemplate = async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    if (!templateCode.trim() || !templateName.trim()) {
      setActionError(
        t("admin.notify.push.form.templateRequired", "Template code and name are required."),
      );
      return;
    }
    setBusy(true);
    resetAction();
    try {
      if (editingTemplate) {
        await admin.updateTemplate(applicationId, environmentName, editingTemplate.templateId, {
          name: templateName.trim(),
          titleTemplate: templateTitle.trim() || undefined,
          bodyTemplate: templateBody.trim() || undefined,
          defaultOptions: editingTemplate.defaultOptions,
          status: templateStatus,
          expectedVersion: editingTemplate.version,
        });
      } else {
        await admin.createTemplate(applicationId, environmentName, {
          templateCode: templateCode.trim(),
          name: templateName.trim(),
          titleTemplate: templateTitle.trim() || undefined,
          bodyTemplate: templateBody.trim() || undefined,
          status: templateStatus,
        });
      }
      resetTemplateForm();
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch (caught) {
      setActionError(
        isConflictError(caught)
          ? t("admin.notify.common.conflict")
          : t("admin.notify.common.saveFailed"),
      );
    } finally {
      setBusy(false);
    }
  };

  const removeTemplate = async (template: MessagingPushTemplate) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      await admin.deleteTemplate(applicationId, environmentName, template.templateId);
      setNotice(t("admin.notify.common.deleted"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const submitCredential = async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    const name = newCredentialName.trim();
    if (!name) {
      setActionError(t("admin.notify.push.form.credentialRequired", "Credential name is required."));
      return;
    }
    setBusy(true);
    resetAction();
    try {
      const created = await admin.createCredential(applicationId, environmentName, { name });
      setNewCredentialName("");
      setIssuedKey(created.plaintextKey ?? null);
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const revokeCredential = async (credential: MessagingPushCredential) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      await admin.revokeCredential(applicationId, environmentName, credential.credentialId);
      setIssuedKey(null);
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const rotateCredential = async (credential: MessagingPushCredential) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      const rotated = await admin.rotateCredential(
        applicationId,
        environmentName,
        credential.credentialId,
      );
      setIssuedKey(rotated.plaintextKey ?? null);
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const unregisterDevice = async (device: MessagingPushEndpoint) => {
    if (!applicationId || !environmentName) {
      return;
    }
    setBusy(true);
    resetAction();
    try {
      await admin.unregisterDevice(applicationId, environmentName, device.endpointId);
      setNotice(t("admin.notify.common.deleted"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const sendTemplateTest = async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    if (!templateCode.trim()) {
      setActionError(t("admin.notify.push.form.templateRequired", "Template code and name are required."));
      return;
    }
    if (testTargetType !== "all" && !testTargetValue.trim()) {
      setActionError(t("admin.notify.push.form.targetRequired", "Target value is required."));
      return;
    }
    const missing = templateVariables.filter((name) => !(previewValues[name] ?? "").trim());
    if (missing.length > 0) {
      setActionError(
        t("admin.notify.push.templates.missingVariables", "Fill in sample values for: {{names}}", {
          names: missing.join(", "),
        }),
      );
      return;
    }
    setBusy(true);
    resetAction();
    try {
      const target =
        testTargetType === "all"
          ? { type: "all" as const }
          : {
              type: testTargetType as "user" | "topic" | "device",
              value: testTargetValue.trim(),
            };
      await admin.sendMessage(
        applicationId,
        environmentName,
        {
          templateCode: templateCode.trim(),
          variables: previewValues,
          target,
        },
        `template-test-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`,
      );
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  const submitMessage = async () => {
    if (!applicationId || !environmentName) {
      return;
    }
    const target =
      sendTargetType === "all"
        ? { type: "all" as const }
        : {
            type: sendTargetType as "user" | "topic" | "device",
            value: sendTargetValue.trim(),
          };
    if (sendTargetType !== "all" && !sendTargetValue.trim()) {
      setActionError(t("admin.notify.push.form.targetRequired", "Target value is required."));
      return;
    }
    setBusy(true);
    setActionError(null);
    try {
      await admin.sendMessage(
        applicationId,
        environmentName,
        {
          title: sendTitle.trim() || undefined,
          body: sendBody.trim() || undefined,
          target,
        },
        `console-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`,
      );
      setSendTitle("");
      setSendBody("");
      setSendTargetValue("");
      setPanel("none");
      setNotice(t("admin.notify.common.saved"));
      await loadEnvironmentData();
    } catch {
      setActionError(t("admin.notify.common.saveFailed"));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    setLimits(limitsFromEnvironment(selectedEnvironment));
    setSaveError(null);
  }, [selectedEnvironment]);

  const saveLimits = async () => {
    if (!applicationId || !selectedEnvironment) {
      return;
    }
    setSaving(true);
    setSaveError(null);
    setNotice(null);
    try {
      const updated = await admin.updateEnvironment(
        applicationId,
        selectedEnvironment.environment,
        {
          monthlyMessageQuota: limits.monthlyMessageQuota.trim() || "0",
          rateLimitPerMinute: limits.rateLimitPerMinute.trim() || "0",
          messageRetentionDays: limits.messageRetentionDays.trim() || "0",
          expectedVersion: selectedEnvironment.version,
        },
      );
      setEnvironments((items) =>
        items.map((item) =>
          item.environment === updated.environment ? updated : item,
        ),
      );
      setNotice(t("admin.notify.common.saved"));
    } catch (caught) {
      setSaveError(
        isConflictError(caught)
          ? t("admin.notify.common.conflict")
          : t("admin.notify.common.saveFailed"),
      );
    } finally {
      setSaving(false);
    }
  };

  const providerName = (account: MessagingPushProviderAccount) => account.provider;

  const applicationOptions = applications.map((item) => ({
    value: item.applicationId,
    label: `${item.name} (${item.appKey})`,
  }));
  const environmentOptions = (environments.length > 0
    ? environments.map((item) => item.environment)
    : [...ENVIRONMENTS]
  ).map((value) => ({
    value,
    label: t(`admin.notify.push.environment.${value}`, value),
  }));

  return (
    <PageErrorBoundary>
      <div className="flex h-full min-h-0 w-full min-w-0 flex-col gap-4">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <PageHeader
            title={t("admin.notify.push.title", "Cloud Push")}
            description={t(
              "admin.notify.push.description",
              "Multi-tenant cloud push applications, delivery health, usage, quotas and retention policies.",
            )}
            className=""
          />
          <div className="flex flex-wrap items-center gap-2">
            <SecondaryButton
              onClick={() => {
                resetAction();
                setPanel(panel === "application" ? "none" : "application");
              }}
              disabled={busy}
            >
              <Plus className="mr-1.5 inline h-3.5 w-3.5" aria-hidden="true" />
              {t("admin.notify.push.actions.newApplication", "New application")}
            </SecondaryButton>
            <SecondaryButton
              onClick={() => {
                resetAction();
                setPanel(panel === "message" ? "none" : "message");
              }}
              disabled={!selectedEnvironment || busy}
            >
              <Send className="mr-1.5 inline h-3.5 w-3.5" aria-hidden="true" />
              {t("admin.notify.push.actions.sendMessage", "Send message")}
            </SecondaryButton>
            <SecondaryButton onClick={() => void loadApplications()} disabled={loading}>
              <RefreshCcw className="mr-1.5 inline h-3.5 w-3.5" aria-hidden="true" />
              {t("admin.notify.common.refresh")}
            </SecondaryButton>
          </div>
        </div>

        <div className={`${CARD_CLASS} grid gap-3 p-4 md:grid-cols-2`}>
          <Field label={t("admin.notify.push.application", "Application")}>
            <SelectInput
              value={applicationId}
              onChange={setApplicationId}
              options={
                applicationOptions.length > 0
                  ? applicationOptions
                  : [{ value: "", label: t("admin.notify.push.noApplications", "No push applications yet") }]
              }
              disabled={applicationOptions.length === 0}
              ariaLabel={t("admin.notify.push.application", "Application")}
            />
          </Field>
          <Field label={t("admin.notify.push.environmentLabel", "Environment")}>
            <SelectInput
              value={environmentName}
              onChange={setEnvironmentName}
              options={environmentOptions}
              disabled={!applicationId}
              ariaLabel={t("admin.notify.push.environmentLabel", "Environment")}
            />
          </Field>
        </div>

        {actionError ? (
          <p className="flex items-center gap-1.5 text-xs text-rose-600 dark:text-rose-400" role="alert">
            <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
            {actionError}
          </p>
        ) : null}
        {notice && panel === "none" ? (
          <p className="flex items-center gap-1.5 text-xs text-emerald-600 dark:text-emerald-400" role="status">
            <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
            {notice}
          </p>
        ) : null}

        {panel === "application" ? (
          <section className={`${CARD_CLASS} grid gap-3 p-4 md:grid-cols-2`} aria-label={t("admin.notify.push.actions.newApplication", "New application")}>
            <Field label={t("admin.notify.push.form.name", "Application name")}>
              <TextInput
                value={newAppName}
                onChange={setNewAppName}
                disabled={busy}
                placeholder={t("admin.notify.push.form.namePlaceholder", "e.g. Mobile App")}
              />
            </Field>
            <Field label={t("admin.notify.push.form.description", "Description")}>
              <TextInput
                value={newAppDescription}
                onChange={setNewAppDescription}
                disabled={busy}
              />
            </Field>
            <div className="flex justify-end gap-2 md:col-span-2">
              <SecondaryButton onClick={() => setPanel("none")} disabled={busy}>
                {t("admin.notify.common.cancel")}
              </SecondaryButton>
              <PrimaryButton onClick={() => void submitApplication()} disabled={busy}>
                {busy ? t("admin.notify.common.saving") : t("admin.notify.common.save")}
              </PrimaryButton>
            </div>
          </section>
        ) : null}

        {panel === "message" ? (
          <section className={`${CARD_CLASS} grid gap-3 p-4 md:grid-cols-2`} aria-label={t("admin.notify.push.actions.sendMessage", "Send message")}>
            <Field label={t("admin.notify.push.form.title", "Title")}>
              <TextInput value={sendTitle} onChange={setSendTitle} disabled={busy} />
            </Field>
            <Field label={t("admin.notify.push.form.targetType", "Target type")}>
              <SelectInput
                value={sendTargetType}
                onChange={setSendTargetType}
                disabled={busy}
                options={[
                  { value: "user", label: t("admin.notify.push.form.target.user", "User") },
                  { value: "topic", label: t("admin.notify.push.form.target.topic", "Topic") },
                  { value: "device", label: t("admin.notify.push.form.target.device", "Device") },
                  { value: "all", label: t("admin.notify.push.form.target.all", "All devices") },
                ]}
              />
            </Field>
            <Field label={t("admin.notify.push.form.body", "Body")}>
              <TextInput value={sendBody} onChange={setSendBody} disabled={busy} />
            </Field>
            {sendTargetType === "all" ? null : (
              <Field label={t("admin.notify.push.form.targetValue", "Target value")}>
                <TextInput
                  value={sendTargetValue}
                  onChange={setSendTargetValue}
                  disabled={busy}
                  placeholder={t("admin.notify.push.form.targetValuePlaceholder", "user:42 / topic name / device key")}
                />
              </Field>
            )}
            <div className="flex justify-end gap-2 md:col-span-2">
              <SecondaryButton onClick={() => setPanel("none")} disabled={busy}>
                {t("admin.notify.common.cancel")}
              </SecondaryButton>
              <PrimaryButton onClick={() => void submitMessage()} disabled={busy || !selectedEnvironment}>
                {busy ? t("admin.notify.common.saving") : t("admin.notify.push.form.send", "Send")}
              </PrimaryButton>
            </div>
          </section>
        ) : null}

        {loading && applications.length === 0 ? (
          <LoadingState label={t("admin.notify.common.loading")} />
        ) : error ? (
          <ErrorState
            message={error}
            onRetry={() => void loadApplications()}
            retryLabel={t("admin.notify.common.retry")}
          />
        ) : applications.length === 0 ? (
          <div className={`${CARD_CLASS} p-6 text-center text-sm text-slate-500 dark:text-slate-400`}>
            {t(
              "admin.notify.push.empty",
              "Create a push application through the messaging backend API to start using cloud push.",
            )}
          </div>
        ) : (
          <>
            <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
              {[
                {
                  label: t("admin.notify.push.metrics.messages", "Messages"),
                  value: dashboard?.totalMessages ?? "0",
                  tone: "text-slate-800 dark:text-white",
                },
                {
                  label: t("admin.notify.push.metrics.sent", "Sent messages"),
                  value: dashboard?.sentMessages ?? "0",
                  tone: "text-emerald-600 dark:text-emerald-400",
                },
                {
                  label: t("admin.notify.push.metrics.failedDeliveries", "Failed deliveries"),
                  value: dashboard?.failedDeliveries ?? "0",
                  tone: "text-rose-600 dark:text-rose-400",
                },
                {
                  label: t("admin.notify.push.metrics.successRate", "Delivery success"),
                  value: `${(((dashboard?.successRate ?? 0) * 100)).toFixed(1)}%`,
                  tone: "text-sky-600 dark:text-sky-400",
                },
              ].map((item) => (
                <div key={item.label} className={`${CARD_CLASS} p-4`}>
                  <p className="text-xs text-slate-500 dark:text-slate-400">{item.label}</p>
                  <p className={`mt-1 text-xl font-semibold tabular-nums ${item.tone}`}>{item.value}</p>
                </div>
              ))}
            </div>

            <div className="grid gap-4 xl:grid-cols-2">
              <section className={`${CARD_CLASS} p-4`} aria-label={t("admin.notify.push.limits.title", "Environment limits")}>
                <div className="mb-3 flex items-center justify-between gap-2">
                  <h2 className="text-sm font-semibold text-slate-800 dark:text-white">
                    {t("admin.notify.push.limits.title", "Environment limits")}
                  </h2>
                  {selectedEnvironment ? (
                    <span
                      className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${
                        selectedEnvironment.enabled
                          ? "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300"
                          : "bg-slate-100 text-slate-600 dark:bg-white/10 dark:text-slate-300"
                      }`}
                    >
                      {selectedEnvironment.enabled
                        ? t("admin.notify.common.enabled")
                        : t("admin.notify.push.disabled", "Disabled")}
                    </span>
                  ) : null}
                </div>
                <div className="grid gap-3 md:grid-cols-3">
                  <Field
                    label={t("admin.notify.push.limits.monthlyQuota", "Monthly quota")}
                    hint={t("admin.notify.push.limits.zeroUnlimited", "0 = unlimited")}
                  >
                    <TextInput
                      value={limits.monthlyMessageQuota}
                      onChange={(value) =>
                        setLimits((current) => ({ ...current, monthlyMessageQuota: value }))
                      }
                      type="number"
                      disabled={!selectedEnvironment || saving}
                    />
                  </Field>
                  <Field
                    label={t("admin.notify.push.limits.rateLimit", "Per-minute rate limit")}
                    hint={t("admin.notify.push.limits.zeroUnlimited", "0 = unlimited")}
                  >
                    <TextInput
                      value={limits.rateLimitPerMinute}
                      onChange={(value) =>
                        setLimits((current) => ({ ...current, rateLimitPerMinute: value }))
                      }
                      type="number"
                      disabled={!selectedEnvironment || saving}
                    />
                  </Field>
                  <Field
                    label={t("admin.notify.push.limits.retention", "Message retention (days)")}
                    hint={t("admin.notify.push.limits.zeroUnlimited", "0 = unlimited")}
                  >
                    <TextInput
                      value={limits.messageRetentionDays}
                      onChange={(value) =>
                        setLimits((current) => ({ ...current, messageRetentionDays: value }))
                      }
                      type="number"
                      disabled={!selectedEnvironment || saving}
                    />
                  </Field>
                </div>
                {saveError ? (
                  <p className="mt-3 flex items-center gap-1.5 text-xs text-rose-600 dark:text-rose-400" role="alert">
                    <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
                    {saveError}
                  </p>
                ) : null}
                {notice ? (
                  <p className="mt-3 flex items-center gap-1.5 text-xs text-emerald-600 dark:text-emerald-400" role="status">
                    <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
                    {notice}
                  </p>
                ) : null}
                <div className="mt-3 flex justify-end">
                  <PrimaryButton onClick={() => void saveLimits()} disabled={!selectedEnvironment || saving}>
                    {saving ? t("admin.notify.common.saving") : t("admin.notify.common.save")}
                  </PrimaryButton>
                </div>
              </section>

              <section className={`${CARD_CLASS} p-4`} aria-label={t("admin.notify.push.usage.title", "Monthly usage")}>
                <h2 className="mb-3 text-sm font-semibold text-slate-800 dark:text-white">
                  {t("admin.notify.push.usage.title", "Monthly usage")}
                  {usage?.period ? ` · ${usage.period}` : ""}
                </h2>
                <dl className="grid grid-cols-2 gap-3 text-xs sm:grid-cols-3">
                  {[
                    [t("admin.notify.push.usage.accepted", "Accepted"), usage?.accepted ?? "0"],
                    [t("admin.notify.push.usage.sent", "Sent"), usage?.sent ?? "0"],
                    [t("admin.notify.push.usage.delivered", "Delivered"), usage?.delivered ?? "0"],
                    [t("admin.notify.push.usage.failed", "Failed"), usage?.failed ?? "0"],
                    [t("admin.notify.push.usage.opened", "Opened"), usage?.opened ?? "0"],
                  ].map(([label, value]) => (
                    <div key={label} className="rounded-lg bg-slate-50 p-3 dark:bg-white/5">
                      <dt className="text-slate-500 dark:text-slate-400">{label}</dt>
                      <dd className="mt-1 text-base font-semibold tabular-nums text-slate-800 dark:text-white">
                        {value}
                      </dd>
                    </div>
                  ))}
                </dl>
                <div className="mb-2 mt-4 flex items-center justify-between gap-2">
                  <h3 className="text-xs font-semibold text-slate-700 dark:text-slate-200">
                    {t("admin.notify.push.providers.title", "Provider accounts")}
                  </h3>
                  <button
                    type="button"
                    onClick={() => void openProviderForm()}
                    disabled={!selectedEnvironment || busy}
                    className="rounded border border-slate-300 px-2 py-1 text-[11px] font-medium text-slate-600 transition hover:bg-slate-50 disabled:opacity-50 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/5"
                  >
                    {t("admin.notify.push.providers.add", "Add provider account")}
                  </button>
                </div>
                {panel === "provider" ? (
                  <div className="mb-3 space-y-3 rounded-lg border border-slate-200 p-3 dark:border-white/10">
                    <div className="grid gap-3 md:grid-cols-2">
                      <Field label={t("admin.notify.push.form.provider", "Provider")}>
                        <SelectInput
                          value={providerCode}
                          onChange={setProviderCode}
                          disabled={busy || editingProvider !== null}
                          options={
                            providers.length > 0
                              ? providers.map((item) => ({
                                  value: item.code,
                                  label: `${item.displayName} (${item.code})`,
                                }))
                              : [{ value: "", label: t("admin.notify.common.loading") }]
                          }
                        />
                      </Field>
                      <Field label={t("admin.notify.push.form.accountName", "Account name")}>
                        <TextInput
                          value={providerAccountName}
                          onChange={setProviderAccountName}
                          disabled={busy}
                        />
                      </Field>
                    </div>
                    <Field
                      label={t("admin.notify.push.form.configJson", "Config JSON")}
                      hint={t("admin.notify.push.form.jsonHint", "Non-secret provider configuration object.")}
                    >
                      <TextAreaInput
                        value={providerConfig}
                        onChange={setProviderConfig}
                        rows={3}
                        className="text-xs"
                        ariaLabel={t("admin.notify.push.form.configJson", "Config JSON")}
                      />
                    </Field>
                    <Field
                      label={t("admin.notify.push.form.secretJson", "Secret JSON")}
                      hint={
                        editingProvider
                          ? t("admin.notify.push.form.secretOptionalHint", "Leave empty to keep the current encrypted secret; enter JSON to rotate it.")
                          : t("admin.notify.push.form.secretHint", "Encrypted at rest; never returned by the API.")
                      }
                    >
                      <TextAreaInput
                        value={providerSecret}
                        onChange={setProviderSecret}
                        rows={3}
                        className="text-xs"
                        ariaLabel={t("admin.notify.push.form.secretJson", "Secret JSON")}
                      />
                    </Field>
                    <div className="flex items-center gap-2 text-xs text-slate-600 dark:text-slate-300">
                      <ToggleInput
                        checked={providerDefault}
                        onChange={setProviderDefault}
                        disabled={busy}
                        ariaLabel={t("admin.notify.push.form.isDefault", "Default account for this provider")}
                      />
                      {t("admin.notify.push.form.isDefault", "Default account for this provider")}
                    </div>
                    <div className="flex justify-end gap-2">
                      <SecondaryButton
                        onClick={() => {
                          resetProviderForm();
                          setPanel("none");
                        }}
                        disabled={busy}
                      >
                        {t("admin.notify.common.cancel")}
                      </SecondaryButton>
                      <PrimaryButton onClick={() => void submitProviderAccount()} disabled={busy}>
                        {busy ? t("admin.notify.common.saving") : t("admin.notify.common.save")}
                      </PrimaryButton>
                    </div>
                  </div>
                ) : null}
                {accounts.length === 0 ? (
                  <p className="text-xs text-slate-500 dark:text-slate-400">
                    {t("admin.notify.push.providers.empty", "No provider account configured for this environment.")}
                  </p>
                ) : (
                  <ul className="space-y-1.5">
                    {accounts.slice(0, 8).map((account) => (
                      <li
                        key={account.providerAccountId}
                        className="flex items-center justify-between gap-2 rounded-lg border border-slate-100 px-3 py-2 text-xs dark:border-white/10"
                      >
                        <span className="min-w-0 truncate text-slate-700 dark:text-slate-200">
                          <Smartphone className="mr-1.5 inline h-3.5 w-3.5" aria-hidden="true" />
                          {providerName(account)} · {account.name}
                        </span>
                        <span className="flex shrink-0 items-center gap-1.5">
                          <span
                            className={`rounded-full px-2 py-0.5 ${
                              account.enabled
                                ? "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300"
                                : "bg-slate-100 text-slate-600 dark:bg-white/10 dark:text-slate-300"
                            }`}
                          >
                            {account.enabled
                              ? t("admin.notify.providers.enabled")
                              : t("admin.notify.providers.disabled")}
                          </span>
                          <button
                            type="button"
                            onClick={() => void startEditProvider(account)}
                            disabled={busy}
                            className="rounded border border-slate-300 px-1.5 py-0.5 text-[10px] text-slate-600 hover:bg-slate-50 disabled:opacity-50 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/5"
                          >
                            {t("admin.notify.common.edit")}
                          </button>
                          <button
                            type="button"
                            onClick={() => void toggleProviderAccount(account)}
                            disabled={busy}
                            className="rounded border border-slate-300 px-1.5 py-0.5 text-[10px] text-slate-600 hover:bg-slate-50 disabled:opacity-50 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/5"
                          >
                            {account.enabled
                              ? t("admin.notify.push.actions.disable", "Disable")
                              : t("admin.notify.push.actions.enable", "Enable")}
                          </button>
                          <button
                            type="button"
                            onClick={() => void removeProviderAccount(account)}
                            disabled={busy}
                            className="rounded border border-rose-200 px-1.5 py-0.5 text-[10px] text-rose-600 hover:bg-rose-50 disabled:opacity-50 dark:border-rose-500/30 dark:text-rose-300 dark:hover:bg-rose-500/10"
                          >
                            {t("admin.notify.common.delete")}
                          </button>
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </div>

            <section className={`${CARD_CLASS} p-4`} aria-label={t("admin.notify.push.credentials.title", "Server API keys")}>
              <div className="mb-3 flex items-center justify-between gap-2">
                <h2 className="text-sm font-semibold text-slate-800 dark:text-white">
                  {t("admin.notify.push.credentials.title", "Server API keys")}
                </h2>
                <span className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.messages.count", "{{count}} shown", { count: credentials.length })}
                </span>
              </div>
              <div className="mb-3 flex flex-wrap items-end gap-2">
                <div className="min-w-[220px] flex-1">
                  <TextInput
                    value={newCredentialName}
                    onChange={setNewCredentialName}
                    disabled={busy}
                    placeholder={t("admin.notify.push.form.credentialName", "Key name (e.g. order-service)")}
                  />
                </div>
                <PrimaryButton onClick={() => void submitCredential()} disabled={busy}>
                  {t("admin.notify.push.actions.newCredential", "Create key")}
                </PrimaryButton>
              </div>
              {issuedKey ? (
                <div className="mb-3 rounded-lg border border-amber-200 bg-amber-50 p-3 text-xs text-amber-800 dark:border-amber-500/30 dark:bg-amber-500/10 dark:text-amber-200">
                  <p className="font-medium">
                    {t("admin.notify.push.credentials.issuedOnce", "Copy this key now; it will not be shown again.")}
                  </p>
                  <code className="mt-1 block break-all font-mono text-[11px]">{issuedKey}</code>
                </div>
              ) : null}
              {credentials.length === 0 ? (
                <p className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.credentials.empty", "No server API keys in this environment yet.")}
                </p>
              ) : (
                <ul className="space-y-1.5">
                  {credentials.map((credential) => (
                    <li
                      key={credential.credentialId}
                      className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-100 px-3 py-2 text-xs dark:border-white/10"
                    >
                      <span className="min-w-0">
                        <span className="font-medium text-slate-700 dark:text-slate-200">
                          {credential.name}
                        </span>{" "}
                        <span className="font-mono text-[11px] text-slate-500 dark:text-slate-400">
                          {credential.keyPrefix}
                        </span>
                        <span className="ml-2 text-[10px] text-slate-400 dark:text-slate-500">
                          {credential.scopes.join(", ")}
                        </span>
                      </span>
                      <span className="flex shrink-0 items-center gap-1.5">
                        <span
                          className={`rounded-full px-2 py-0.5 text-[10px] ${
                            credential.status === "active"
                              ? "bg-emerald-50 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300"
                              : "bg-slate-100 text-slate-600 dark:bg-white/10 dark:text-slate-300"
                          }`}
                        >
                          {credential.status}
                        </span>
                        {credential.status === "active" ? (
                          <>
                            <button
                              type="button"
                              onClick={() => void rotateCredential(credential)}
                              disabled={busy}
                              className="rounded border border-slate-300 px-1.5 py-0.5 text-[10px] text-slate-600 hover:bg-slate-50 disabled:opacity-50 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/5"
                            >
                              {t("admin.notify.push.actions.rotate", "Rotate")}
                            </button>
                            <button
                              type="button"
                              onClick={() => void revokeCredential(credential)}
                              disabled={busy}
                              className="rounded border border-rose-200 px-1.5 py-0.5 text-[10px] text-rose-600 hover:bg-rose-50 disabled:opacity-50 dark:border-rose-500/30 dark:text-rose-300 dark:hover:bg-rose-500/10"
                            >
                              {t("admin.notify.push.actions.revoke", "Revoke")}
                            </button>
                          </>
                        ) : null}
                      </span>
                    </li>
                  ))}
                </ul>
              )}
            </section>

            <section className={`${CARD_CLASS} p-4`} aria-label={t("admin.notify.push.templates.title", "Message templates")}>
              <div className="mb-3 flex items-center justify-between gap-2">
                <h2 className="text-sm font-semibold text-slate-800 dark:text-white">
                  {t("admin.notify.push.templates.title", "Message templates")}
                </h2>
                <span className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.messages.count", "{{count}} shown", { count: templates.length })}
                </span>
              </div>
              <div className="mb-3 grid gap-2 md:grid-cols-5">
                <TextInput
                  value={templateCode}
                  onChange={setTemplateCode}
                  disabled={busy || editingTemplate !== null}
                  placeholder={t("admin.notify.push.form.templateCode", "template_code")}
                />
                <TextInput
                  value={templateName}
                  onChange={setTemplateName}
                  disabled={busy}
                  placeholder={t("admin.notify.push.form.templateName", "Template name")}
                />
                <TextInput
                  value={templateTitle}
                  onChange={setTemplateTitle}
                  disabled={busy}
                  placeholder={t("admin.notify.push.form.templateTitle", "Title template")}
                />
                <TextInput
                  value={templateBody}
                  onChange={setTemplateBody}
                  disabled={busy}
                  placeholder={t("admin.notify.push.form.templateBody", "Body template")}
                />
                <SelectInput
                  value={templateStatus}
                  onChange={(value) =>
                    setTemplateStatus(value as "draft" | "active" | "disabled")
                  }
                  disabled={busy}
                  ariaLabel={t("admin.notify.push.form.templateStatus", "Status")}
                  options={[
                    { value: "draft", label: t("admin.notify.push.status.draft", "draft") },
                    { value: "active", label: t("admin.notify.push.status.active", "active") },
                    { value: "disabled", label: t("admin.notify.push.status.disabled", "disabled") },
                  ]}
                />
              </div>
              <div className="mb-3 flex justify-end gap-2">
                {editingTemplate ? (
                  <SecondaryButton onClick={resetTemplateForm} disabled={busy}>
                    {t("admin.notify.common.cancel")}
                  </SecondaryButton>
                ) : null}
                <PrimaryButton onClick={() => void submitTemplate()} disabled={busy}>
                  {editingTemplate
                    ? t("admin.notify.common.save")
                    : t("admin.notify.push.actions.newTemplate", "New template")}
                </PrimaryButton>
              </div>
              {templateVariables.length > 0 || templateTitle || templateBody ? (
                <div className="mb-4 rounded-lg border border-slate-200 bg-slate-50/60 p-3 dark:border-white/10 dark:bg-white/[0.03]">
                  <h3 className="mb-2 text-xs font-semibold text-slate-700 dark:text-slate-200">
                    {t("admin.notify.push.templates.previewTitle", "Template preview")}
                  </h3>
                  {templateVariables.length > 0 ? (
                    <div className="mb-3 grid gap-2 md:grid-cols-3">
                      {templateVariables.map((name) => (
                        <Field key={name} label={`{{${name}}}`}>
                          <TextInput
                            value={previewValues[name] ?? ""}
                            onChange={(value) =>
                              setPreviewValues((current) => ({ ...current, [name]: value }))
                            }
                            disabled={busy}
                            placeholder={t(
                              "admin.notify.push.templates.variablePlaceholder",
                              "Sample value",
                            )}
                          />
                        </Field>
                      ))}
                    </div>
                  ) : null}
                  <div className="space-y-1.5 rounded-md border border-slate-200 bg-white p-3 text-xs dark:border-white/10 dark:bg-[#1a1a1a]">
                    {templateTitle ? (
                      <p className="font-medium text-slate-800 dark:text-white">
                        {t("admin.notify.push.form.templateTitle", "Title template")}:{" "}
                        <span className="font-normal">{renderTemplatePreview(templateTitle)}</span>
                      </p>
                    ) : null}
                    {templateBody ? (
                      <p className="whitespace-pre-wrap text-slate-600 dark:text-slate-300">
                        {renderTemplatePreview(templateBody)}
                      </p>
                    ) : null}
                  </div>
                  <div className="mt-3 grid gap-2 md:grid-cols-3">
                    <Field label={t("admin.notify.push.form.targetType", "Target type")}>
                      <SelectInput
                        value={testTargetType}
                        onChange={setTestTargetType}
                        disabled={busy}
                        options={[
                          { value: "user", label: t("admin.notify.push.form.target.user", "User") },
                          { value: "topic", label: t("admin.notify.push.form.target.topic", "Topic") },
                          { value: "device", label: t("admin.notify.push.form.target.device", "Device") },
                          { value: "all", label: t("admin.notify.push.form.target.all", "All devices") },
                        ]}
                      />
                    </Field>
                    {testTargetType === "all" ? (
                      <div className="hidden md:block" />
                    ) : (
                      <Field label={t("admin.notify.push.form.targetValue", "Target value")}>
                        <TextInput
                          value={testTargetValue}
                          onChange={setTestTargetValue}
                          disabled={busy}
                          placeholder={t(
                            "admin.notify.push.form.targetValuePlaceholder",
                            "user:42 / topic name / device key",
                          )}
                        />
                      </Field>
                    )}
                    <div className="flex items-end justify-end">
                      <PrimaryButton
                        onClick={() => void sendTemplateTest()}
                        disabled={busy || !templateCode.trim()}
                      >
                        {t("admin.notify.push.templates.testSend", "Test send")}
                      </PrimaryButton>
                    </div>
                  </div>
                </div>
              ) : null}
              {templates.length === 0 ? (
                <p className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.templates.empty", "No templates in this environment yet.")}
                </p>
              ) : (
                <ul className="space-y-1.5">
                  {templates.map((template) => (
                    <li
                      key={template.templateId}
                      className="flex items-center justify-between gap-2 rounded-lg border border-slate-100 px-3 py-2 text-xs dark:border-white/10"
                    >
                      <span className="min-w-0 truncate text-slate-700 dark:text-slate-200">
                        <span className="font-mono text-[11px] text-sky-600 dark:text-sky-400">
                          {template.templateCode}
                        </span>{" "}
                        · {template.name}
                      </span>
                      <span className="flex shrink-0 items-center gap-2">
                        <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-600 dark:bg-white/10 dark:text-slate-300">
                          {template.status}
                        </span>
                        <button
                          type="button"
                          onClick={() => startEditTemplate(template)}
                          disabled={busy}
                          className="rounded border border-slate-300 px-1.5 py-0.5 text-[10px] text-slate-600 hover:bg-slate-50 disabled:opacity-50 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/5"
                        >
                          {t("admin.notify.common.edit")}
                        </button>
                        <button
                          type="button"
                          onClick={() => void removeTemplate(template)}
                          disabled={busy}
                          className="rounded border border-rose-200 px-1.5 py-0.5 text-[10px] text-rose-600 hover:bg-rose-50 disabled:opacity-50 dark:border-rose-500/30 dark:text-rose-300 dark:hover:bg-rose-500/10"
                        >
                          {t("admin.notify.common.delete")}
                        </button>
                      </span>
                    </li>
                  ))}
                </ul>
              )}
            </section>

            <section className={`${CARD_CLASS} overflow-hidden`} aria-label={t("admin.notify.push.devices.title", "Devices")}>
              <div className="flex items-center justify-between gap-2 border-b border-slate-100 px-4 py-3 dark:border-white/10">
                <h2 className="text-sm font-semibold text-slate-800 dark:text-white">
                  {t("admin.notify.push.devices.title", "Devices")}
                </h2>
                <span className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.messages.count", "{{count}} shown", { count: devices.length })}
                </span>
              </div>
              {devices.length === 0 ? (
                <p className="p-6 text-center text-sm text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.devices.empty", "No devices registered in this environment yet.")}
                </p>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-xs">
                    <thead className="bg-slate-50 text-slate-500 dark:bg-white/5 dark:text-slate-400">
                      <tr>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.user", "User")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.platform", "Platform")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.provider", "Provider")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.status", "Status")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.topics", "Topics")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.devices.action", "Action")}</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100 dark:divide-white/10">
                      {devices.map((device) => (
                        <tr key={device.endpointId}>
                          <td className="max-w-[220px] truncate px-4 py-2 text-slate-700 dark:text-slate-200">
                            {device.externalUserId}
                            <span className="ml-1.5 text-[10px] text-slate-400 dark:text-slate-500">
                              {device.deviceType}
                            </span>
                          </td>
                          <td className="px-4 py-2 text-slate-600 dark:text-slate-300">{device.platform}</td>
                          <td className="px-4 py-2 text-slate-600 dark:text-slate-300">{device.provider}</td>
                          <td className="px-4 py-2">
                            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-700 dark:bg-white/10 dark:text-slate-200">
                              {device.status}
                            </span>
                          </td>
                          <td className="max-w-[200px] truncate px-4 py-2 text-slate-500 dark:text-slate-400">
                            {device.topics.length > 0 ? device.topics.join(", ") : "—"}
                          </td>
                          <td className="px-4 py-2">
                            {device.status !== "unregistered" ? (
                              <button
                                type="button"
                                onClick={() => void unregisterDevice(device)}
                                disabled={busy}
                                className="rounded border border-rose-200 px-1.5 py-0.5 text-[10px] text-rose-600 hover:bg-rose-50 disabled:opacity-50 dark:border-rose-500/30 dark:text-rose-300 dark:hover:bg-rose-500/10"
                              >
                                {t("admin.notify.push.actions.unregister", "Unregister")}
                              </button>
                            ) : null}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            <section className={`${CARD_CLASS} overflow-hidden`} aria-label={t("admin.notify.push.messages.title", "Recent messages")}>
              <div className="flex items-center justify-between gap-2 border-b border-slate-100 px-4 py-3 dark:border-white/10">
                <h2 className="text-sm font-semibold text-slate-800 dark:text-white">
                  {t("admin.notify.push.messages.title", "Recent messages")}
                </h2>
                <span className="text-xs text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.messages.count", "{{count}} shown", { count: messages.length })}
                </span>
              </div>
              {messages.length === 0 ? (
                <p className="p-6 text-center text-sm text-slate-500 dark:text-slate-400">
                  {t("admin.notify.push.messages.empty", "No messages sent in this environment yet.")}
                </p>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-xs">
                    <thead className="bg-slate-50 text-slate-500 dark:bg-white/5 dark:text-slate-400">
                      <tr>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.messages.titleLabel", "Title")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.messages.status", "Status")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.messages.target", "Target")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.messages.deliveries", "Sent / Total")}</th>
                        <th className="px-4 py-2 font-medium">{t("admin.notify.push.messages.created", "Created")}</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100 dark:divide-white/10">
                      {messages.map((message) => (
                        <tr key={message.messageId}>
                          <td className="max-w-[280px] px-4 py-2">
                            <span className="mr-1.5 inline-flex text-sky-500">
                              <Send className="h-3.5 w-3.5" aria-hidden="true" />
                            </span>
                            <span className="text-slate-800 dark:text-slate-100">
                              {message.title || message.templateCode || message.messageId}
                            </span>
                          </td>
                          <td className="px-4 py-2">
                            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[11px] text-slate-700 dark:bg-white/10 dark:text-slate-200">
                              {t(`admin.notify.push.status.${message.status}`, message.status)}
                            </span>
                          </td>
                          <td className="px-4 py-2 text-slate-600 dark:text-slate-300">{message.target.type}</td>
                          <td className="px-4 py-2 tabular-nums text-slate-600 dark:text-slate-300">
                            {message.sentCount} / {message.totalCount}
                          </td>
                          <td className="whitespace-nowrap px-4 py-2 text-slate-500 dark:text-slate-400">
                            {new Date(message.createdAt).toLocaleString()}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>
          </>
        )}
      </div>
    </PageErrorBoundary>
  );
}
