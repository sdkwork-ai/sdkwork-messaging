import {
  Bell,
  Inbox,
  LayoutDashboard,
  Mail,
  MailCheck,
  MailOpen,
  MessageSquareText,
  MessageSquareDashed,
  Send,
  type LucideIcon,
} from "lucide-react";
/**
 * Messaging notify admin contribution metadata.
 *
 * Route records, menu records, and permission hints for a backend-admin
 * domain package stay in the owning package (`sdkwork-messaging`); embedding
 * hosts only compose them by spreading these records into their module
 * registry, permission hints, and route table (same pattern as the IAM, RTC,
 * and TRADE contributions consumed by `sdkwork-cloudrouter`).
 */

export const MESSAGING_ADMIN_DEFAULT_PATH = "/admin/notify/overview";

export interface SdkworkMessagingAdminNotifyModuleDef {
  id: "notifyCenter";
  nameKey: string;
  icon: LucideIcon;
  defaultPath: string;
  pathPrefixes: string[];
}

export const MESSAGING_ADMIN_MODULE_DEF: SdkworkMessagingAdminNotifyModuleDef = {
  id: "notifyCenter",
  nameKey: "admin.header.notifyCenter",
  icon: Send,
  defaultPath: MESSAGING_ADMIN_DEFAULT_PATH,
  pathPrefixes: ["/admin/notify"],
};

export interface SdkworkMessagingAdminNotifyMenuItem {
  path: string;
  labelKey: string;
  icon: LucideIcon;
  iconColor?: string;
}

export interface SdkworkMessagingAdminNotifyMenuGroup {
  groupKey: string;
  items: SdkworkMessagingAdminNotifyMenuItem[];
}

export interface SdkworkMessagingAdminNotifyMenu {
  moduleId: "notifyCenter";
  groups: SdkworkMessagingAdminNotifyMenuGroup[];
}

export const MESSAGING_ADMIN_MENU: SdkworkMessagingAdminNotifyMenu = {
  moduleId: "notifyCenter",
  groups: [
    {
      groupKey: "admin.header.notifyCenter",
      items: [
        {
          path: "/admin/notify/overview",
          labelKey: "admin.menu.notify.overview",
          icon: LayoutDashboard,
          iconColor: "text-indigo-500",
        },
        {
          path: "/admin/notify/push",
          labelKey: "admin.menu.notify.push",
          icon: Bell,
          iconColor: "text-violet-500",
        },
      ],
    },
    {
      groupKey: "admin.menu.notify.channels",
      items: [
        {
          path: "/admin/notify/email",
          labelKey: "admin.menu.notify.emailChannel",
          icon: Mail,
          iconColor: "text-cyan-500",
        },
        {
          path: "/admin/notify/sms",
          labelKey: "admin.menu.notify.smsChannel",
          icon: MessageSquareText,
          iconColor: "text-emerald-500",
        },
      ],
    },
    {
      groupKey: "admin.menu.notify.records",
      items: [
        {
          path: "/admin/notify/email-records",
          labelKey: "admin.menu.notify.emailRecords",
          icon: MailOpen,
          iconColor: "text-sky-500",
        },
        {
          path: "/admin/notify/sms-records",
          labelKey: "admin.menu.notify.smsRecords",
          icon: Inbox,
          iconColor: "text-teal-500",
        },
      ],
    },
    {
      groupKey: "admin.menu.notify.templates",
      items: [
        {
          path: "/admin/notify/email-templates",
          labelKey: "admin.menu.notify.emailTemplates",
          icon: MailCheck,
          iconColor: "text-sky-500",
        },
        {
          path: "/admin/notify/sms-templates",
          labelKey: "admin.menu.notify.smsTemplates",
          icon: MessageSquareDashed,
          iconColor: "text-teal-500",
        },
      ],
    },
  ],
};

export interface SdkworkMessagingAdminNotifyRouteRecord {
  path: string;
  requiredPermission: string;
  redirectTo?: string;
  screen:
    | "overview"
    | "email-channel"
    | "sms-channel"
    | "email-records"
    | "sms-records"
    | "email-templates"
    | "sms-templates"
    | "push";
}

export const MESSAGING_ADMIN_ROUTE_RECORDS: readonly SdkworkMessagingAdminNotifyRouteRecord[] = [
  {
    path: "notify",
    requiredPermission: "cloudrouter.admin.access",
    redirectTo: MESSAGING_ADMIN_DEFAULT_PATH,
    screen: "overview",
  },
  {
    path: "notify/overview",
    requiredPermission: "cloudrouter.admin.access",
    screen: "overview",
  },
  {
    path: "notify/push",
    requiredPermission: "cloudrouter.admin.access",
    screen: "push",
  },
  {
    path: "notify/email",
    requiredPermission: "cloudrouter.admin.access",
    screen: "email-channel",
  },
  {
    path: "notify/sms",
    requiredPermission: "cloudrouter.admin.access",
    screen: "sms-channel",
  },
  {
    path: "notify/email-records",
    requiredPermission: "cloudrouter.admin.access",
    screen: "email-records",
  },
  {
    path: "notify/sms-records",
    requiredPermission: "cloudrouter.admin.access",
    screen: "sms-records",
  },
  {
    path: "notify/email-templates",
    requiredPermission: "cloudrouter.admin.access",
    screen: "email-templates",
  },
  {
    path: "notify/sms-templates",
    requiredPermission: "cloudrouter.admin.access",
    screen: "sms-templates",
  },
];

export interface SdkworkMessagingAdminNotifyPermissionHint {
  pathPrefix: string;
  requiredPermission: string;
}

export const MESSAGING_ADMIN_PERMISSION_HINTS: readonly SdkworkMessagingAdminNotifyPermissionHint[] = [
  { pathPrefix: "/admin/notify", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/overview", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/push", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/email", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/sms", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/email-records", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/sms-records", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/email-templates", requiredPermission: "cloudrouter.admin.access" },
  { pathPrefix: "/admin/notify/sms-templates", requiredPermission: "cloudrouter.admin.access" },
];
