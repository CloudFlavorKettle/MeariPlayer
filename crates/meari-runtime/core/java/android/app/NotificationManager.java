/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import dev.meari.android.Host;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;

/**
 * 알림을 띄우고 거두는 곳. 띄운 알림은 런타임에 알려서 창이 윈도우의 알림으로 보여 준다
 * (제목과 글만). 사용자가 알림을 누르면 알림에 적어 둔 일(contentIntent)을 한다.
 */
public class NotificationManager {
    public static final int IMPORTANCE_UNSPECIFIED = -1000;
    public static final int IMPORTANCE_NONE = 0;
    public static final int IMPORTANCE_MIN = 1;
    public static final int IMPORTANCE_LOW = 2;
    public static final int IMPORTANCE_DEFAULT = 3;
    public static final int IMPORTANCE_HIGH = 4;
    public static final int IMPORTANCE_MAX = 5;
    public static final int INTERRUPTION_FILTER_UNKNOWN = 0;
    public static final int INTERRUPTION_FILTER_ALL = 1;

    /** 떠 있는 알림들 (꼬리표|번호 → 알림). */
    private static final HashMap<String, Notification> active =
            new HashMap<String, Notification>();
    private static final HashMap<String, NotificationChannel> channels =
            new HashMap<String, NotificationChannel>();

    private static String key(String tag, int id) {
        return (tag == null ? "" : tag) + "|" + id;
    }

    static void post(String tag, int id, Notification notification) {
        if (notification == null) {
            throw new IllegalArgumentException("notification == null");
        }
        String key = key(tag, id);
        active.put(key, notification);
        Host.notifyPost(key, notification.title(), notification.text(),
                (notification.flags & Notification.FLAG_ONGOING_EVENT) != 0);
    }

    static void remove(String tag, int id) {
        String key = key(tag, id);
        if (active.remove(key) != null) {
            Host.notifyCancel(key);
        }
    }

    /** 런타임이 부른다: 사용자가 이 알림을 눌렀다. */
    public static void clicked(String key) {
        Notification notification = active.get(key);
        if (notification == null) {
            return;
        }
        if ((notification.flags & Notification.FLAG_AUTO_CANCEL) != 0) {
            active.remove(key);
            Host.notifyCancel(key);
        }
        if (notification.contentIntent != null) {
            try {
                notification.contentIntent.send();
            } catch (PendingIntent.CanceledException e) {
                // 거둔 일이면 할 것이 없다.
            }
        }
    }

    public void notify(int id, Notification notification) {
        post(null, id, notification);
    }

    public void notify(String tag, int id, Notification notification) {
        post(tag, id, notification);
    }

    public void cancel(int id) {
        remove(null, id);
    }

    public void cancel(String tag, int id) {
        remove(tag, id);
    }

    public void cancelAll() {
        Object[] keys = active.keySet().toArray();
        for (Object key : keys) {
            // 서비스가 일하는 동안 띄워 둔 알림은 서비스가 거둔다.
            Notification notification = active.get(key);
            if ((notification.flags & Notification.FLAG_FOREGROUND_SERVICE) == 0) {
                active.remove(key);
                Host.notifyCancel((String) key);
            }
        }
    }

    public boolean areNotificationsEnabled() {
        return true;
    }

    public int getImportance() {
        return IMPORTANCE_DEFAULT;
    }

    public int getCurrentInterruptionFilter() {
        return INTERRUPTION_FILTER_ALL;
    }

    public boolean isNotificationPolicyAccessGranted() {
        return false;
    }

    // 채널 묶음: 기억만 한다.
    private final java.util.ArrayList<NotificationChannelGroup> groups =
            new java.util.ArrayList<NotificationChannelGroup>();

    public void createNotificationChannelGroup(NotificationChannelGroup group) {
        deleteNotificationChannelGroup(group.getId());
        groups.add(group);
    }

    public void createNotificationChannelGroups(java.util.List<NotificationChannelGroup> list) {
        for (int i = 0; i < list.size(); i++) {
            createNotificationChannelGroup(list.get(i));
        }
    }

    public java.util.List<NotificationChannelGroup> getNotificationChannelGroups() {
        return new java.util.ArrayList<NotificationChannelGroup>(groups);
    }

    public NotificationChannelGroup getNotificationChannelGroup(String id) {
        for (int i = 0; i < groups.size(); i++) {
            if (groups.get(i).getId().equals(id)) {
                return groups.get(i);
            }
        }
        return null;
    }

    public void deleteNotificationChannelGroup(String id) {
        for (int i = groups.size() - 1; i >= 0; i--) {
            if (groups.get(i).getId().equals(id)) {
                groups.remove(i);
            }
        }
    }

    public void createNotificationChannel(NotificationChannel channel) {
        channels.put(channel.getId(), channel);
    }

    public void createNotificationChannels(List<NotificationChannel> list) {
        for (NotificationChannel channel : list) {
            createNotificationChannel(channel);
        }
    }

    public NotificationChannel getNotificationChannel(String channelId) {
        return channels.get(channelId);
    }

    public List<NotificationChannel> getNotificationChannels() {
        return new ArrayList<NotificationChannel>(channels.values());
    }

    public void deleteNotificationChannel(String channelId) {
        channels.remove(channelId);
    }
}
