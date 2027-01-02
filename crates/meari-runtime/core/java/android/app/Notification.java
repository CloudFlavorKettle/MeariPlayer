/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.drawable.Icon;
import android.media.AudioAttributes;
import android.net.Uri;
import android.os.Bundle;
import android.widget.RemoteViews;
import java.util.ArrayList;

/**
 * 알림 하나. 메아리가 보여 주는 것은 제목과 글뿐이고(윈도우의 알림으로), 누르면
 * contentIntent를 한다. 그림·단추·소리·진동·꾸밈은 기억만 한다.
 */
public class Notification {
    public static final int DEFAULT_ALL = -1;
    public static final int DEFAULT_SOUND = 1;
    public static final int DEFAULT_VIBRATE = 2;
    public static final int DEFAULT_LIGHTS = 4;
    public static final int FLAG_SHOW_LIGHTS = 0x1;
    public static final int FLAG_ONGOING_EVENT = 0x2;
    public static final int FLAG_INSISTENT = 0x4;
    public static final int FLAG_ONLY_ALERT_ONCE = 0x8;
    public static final int FLAG_AUTO_CANCEL = 0x10;
    public static final int FLAG_NO_CLEAR = 0x20;
    public static final int FLAG_FOREGROUND_SERVICE = 0x40;
    public static final int FLAG_GROUP_SUMMARY = 0x200;
    public static final int PRIORITY_MIN = -2;
    public static final int PRIORITY_LOW = -1;
    public static final int PRIORITY_DEFAULT = 0;
    public static final int PRIORITY_HIGH = 1;
    public static final int PRIORITY_MAX = 2;
    public static final int VISIBILITY_SECRET = -1;
    public static final int VISIBILITY_PRIVATE = 0;
    public static final int VISIBILITY_PUBLIC = 1;
    public static final int FOREGROUND_SERVICE_DEFAULT = 0;
    public static final int FOREGROUND_SERVICE_IMMEDIATE = 1;
    public static final int FOREGROUND_SERVICE_DEFERRED = 2;
    public static final String CATEGORY_CALL = "call";
    public static final String CATEGORY_MESSAGE = "msg";
    public static final String CATEGORY_EMAIL = "email";
    public static final String CATEGORY_EVENT = "event";
    public static final String CATEGORY_ALARM = "alarm";
    public static final String CATEGORY_PROGRESS = "progress";
    public static final String CATEGORY_ERROR = "err";
    public static final String CATEGORY_TRANSPORT = "transport";
    public static final String CATEGORY_SERVICE = "service";
    public static final String CATEGORY_REMINDER = "reminder";
    public static final String CATEGORY_STATUS = "status";
    public static final String CATEGORY_STOPWATCH = "stopwatch";
    public static final String EXTRA_TITLE = "android.title";
    public static final String EXTRA_TEXT = "android.text";
    public static final String EXTRA_SUB_TEXT = "android.subText";
    public static final String EXTRA_BIG_TEXT = "android.bigText";
    public static final String EXTRA_INFO_TEXT = "android.infoText";

    public int icon;
    public int iconLevel;
    public int number;
    public long when;
    public int flags;
    public int defaults;
    public int priority;
    public int color;
    public int visibility;
    public int ledARGB;
    public int ledOnMS;
    public int ledOffMS;
    public int audioStreamType = -1;
    public String category;
    public CharSequence tickerText;
    public PendingIntent contentIntent;
    public PendingIntent deleteIntent;
    public PendingIntent fullScreenIntent;
    public Bitmap largeIcon;
    public Uri sound;
    public AudioAttributes audioAttributes;
    public long[] vibrate;
    public Bundle extras = new Bundle();
    public RemoteViews contentView;
    public RemoteViews bigContentView;
    public Action[] actions;
    public Notification publicVersion;

    private CharSequence title;
    private CharSequence text;
    private String channel;
    private String group;

    public Notification() {
        when = System.currentTimeMillis();
    }

    public Notification(int icon, CharSequence tickerText, long when) {
        this.icon = icon;
        this.tickerText = tickerText;
        this.when = when;
    }

    String title() {
        return title == null ? null : title.toString();
    }

    String text() {
        CharSequence shown = text != null ? text : tickerText;
        return shown == null ? null : shown.toString();
    }

    public String getChannelId() {
        return channel;
    }

    public String getGroup() {
        return group;
    }

    public Icon getSmallIcon() {
        return icon == 0 ? null : Icon.createWithResource((Context) null, icon);
    }

    @Override
    public String toString() {
        return "Notification(" + title() + ", " + text() + ")";
    }

    /** 알림에 붙이는 단추. */
    public static class Action {
        public int icon;
        public CharSequence title;
        public PendingIntent actionIntent;

        public Action(int icon, CharSequence title, PendingIntent intent) {
            this.icon = icon;
            this.title = title;
            this.actionIntent = intent;
        }

        public Bundle getExtras() {
            return new Bundle();
        }

        public static final class Builder {
            private final int icon;
            private final CharSequence title;
            private final PendingIntent intent;

            public Builder(int icon, CharSequence title, PendingIntent intent) {
                this.icon = icon;
                this.title = title;
                this.intent = intent;
            }

            public Builder(Icon icon, CharSequence title, PendingIntent intent) {
                this(icon == null ? 0 : icon.getResId(), title, intent);
            }

            public Builder addExtras(Bundle extras) {
                return this;
            }

            public Action build() {
                return new Action(icon, title, intent);
            }
        }
    }

    /** 알림의 모양. 메아리는 큰 글(BigTextStyle)의 글만 쓴다. */
    public abstract static class Style {
        CharSequence bigTitle;
        CharSequence bigText;

        public void setBuilder(Builder builder) {
        }
    }

    public static class BigTextStyle extends Style {
        public BigTextStyle() {
        }

        public BigTextStyle(Builder builder) {
        }

        public BigTextStyle setBigContentTitle(CharSequence title) {
            bigTitle = title;
            return this;
        }

        public BigTextStyle setSummaryText(CharSequence text) {
            return this;
        }

        public BigTextStyle bigText(CharSequence text) {
            bigText = text;
            return this;
        }
    }

    public static class InboxStyle extends Style {
        public InboxStyle() {
        }

        public InboxStyle setBigContentTitle(CharSequence title) {
            bigTitle = title;
            return this;
        }

        public InboxStyle setSummaryText(CharSequence text) {
            return this;
        }

        public InboxStyle addLine(CharSequence line) {
            bigText = bigText == null ? line : bigText + "\n" + line;
            return this;
        }
    }

    public static class BigPictureStyle extends Style {
        public BigPictureStyle() {
        }

        public BigPictureStyle setBigContentTitle(CharSequence title) {
            bigTitle = title;
            return this;
        }

        public BigPictureStyle setSummaryText(CharSequence text) {
            return this;
        }

        public BigPictureStyle bigPicture(Bitmap picture) {
            return this;
        }

        public BigPictureStyle bigLargeIcon(Bitmap icon) {
            return this;
        }
    }

    public static class MediaStyle extends Style {
        public MediaStyle() {
        }

        public MediaStyle setShowActionsInCompactView(int... actions) {
            return this;
        }
    }

    public static class DecoratedCustomViewStyle extends Style {
        public DecoratedCustomViewStyle() {
        }
    }

    /** 알림을 만드는 것. */
    public static class Builder {
        private final Context context;
        private final Notification made = new Notification();
        private final ArrayList<Action> actions = new ArrayList<Action>();
        private Style style;

        public Builder(Context context) {
            this.context = context;
        }

        public Builder(Context context, String channelId) {
            this.context = context;
            made.channel = channelId;
        }

        private Builder flag(int flag, boolean on) {
            if (on) {
                made.flags |= flag;
            } else {
                made.flags &= ~flag;
            }
            return this;
        }

        public Builder setContentTitle(CharSequence title) {
            made.title = title;
            return this;
        }

        public Builder setContentText(CharSequence text) {
            made.text = text;
            return this;
        }

        public Builder setSubText(CharSequence text) {
            return this;
        }

        public Builder setContentInfo(CharSequence info) {
            return this;
        }

        public Builder setTicker(CharSequence tickerText) {
            made.tickerText = tickerText;
            return this;
        }

        public Builder setTicker(CharSequence tickerText, RemoteViews views) {
            made.tickerText = tickerText;
            return this;
        }

        public Builder setSmallIcon(int icon) {
            made.icon = icon;
            return this;
        }

        public Builder setSmallIcon(int icon, int level) {
            made.icon = icon;
            made.iconLevel = level;
            return this;
        }

        public Builder setSmallIcon(Icon icon) {
            made.icon = icon == null ? 0 : icon.getResId();
            return this;
        }

        public Builder setLargeIcon(Bitmap icon) {
            made.largeIcon = icon;
            return this;
        }

        public Builder setLargeIcon(Icon icon) {
            return this;
        }

        public Builder setContentIntent(PendingIntent intent) {
            made.contentIntent = intent;
            return this;
        }

        public Builder setDeleteIntent(PendingIntent intent) {
            made.deleteIntent = intent;
            return this;
        }

        public Builder setFullScreenIntent(PendingIntent intent, boolean highPriority) {
            made.fullScreenIntent = intent;
            return this;
        }

        public Builder setWhen(long when) {
            made.when = when;
            return this;
        }

        public Builder setShowWhen(boolean show) {
            return this;
        }

        public Builder setUsesChronometer(boolean b) {
            return this;
        }

        public Builder setChronometerCountDown(boolean countDown) {
            return this;
        }

        public Builder setNumber(int number) {
            made.number = number;
            return this;
        }

        public Builder setOngoing(boolean ongoing) {
            return flag(FLAG_ONGOING_EVENT, ongoing);
        }

        public Builder setOnlyAlertOnce(boolean onlyAlertOnce) {
            return flag(FLAG_ONLY_ALERT_ONCE, onlyAlertOnce);
        }

        public Builder setAutoCancel(boolean autoCancel) {
            return flag(FLAG_AUTO_CANCEL, autoCancel);
        }

        public Builder setLocalOnly(boolean localOnly) {
            return this;
        }

        public Builder setDefaults(int defaults) {
            made.defaults = defaults;
            return this;
        }

        public Builder setPriority(int pri) {
            made.priority = pri;
            return this;
        }

        public Builder setCategory(String category) {
            made.category = category;
            return this;
        }

        public Builder setColor(int argb) {
            made.color = argb;
            return this;
        }

        public Builder setColorized(boolean colorize) {
            return this;
        }

        public Builder setVisibility(int visibility) {
            made.visibility = visibility;
            return this;
        }

        public Builder setPublicVersion(Notification n) {
            made.publicVersion = n;
            return this;
        }

        public Builder setSound(Uri sound) {
            made.sound = sound;
            return this;
        }

        public Builder setSound(Uri sound, int streamType) {
            made.sound = sound;
            return this;
        }

        public Builder setSound(Uri sound, AudioAttributes audioAttributes) {
            made.sound = sound;
            return this;
        }

        public Builder setVibrate(long[] pattern) {
            made.vibrate = pattern;
            return this;
        }

        public Builder setLights(int argb, int onMs, int offMs) {
            made.ledARGB = argb;
            made.ledOnMS = onMs;
            made.ledOffMS = offMs;
            return this;
        }

        public Builder setProgress(int max, int progress, boolean indeterminate) {
            return this;
        }

        public Builder setGroup(String groupKey) {
            made.group = groupKey;
            return this;
        }

        public Builder setGroupSummary(boolean isGroupSummary) {
            return flag(FLAG_GROUP_SUMMARY, isGroupSummary);
        }

        public Builder setSortKey(String sortKey) {
            return this;
        }

        public Builder setChannelId(String channelId) {
            made.channel = channelId;
            return this;
        }

        public Builder setTimeoutAfter(long durationMs) {
            return this;
        }

        public Builder setBadgeIconType(int icon) {
            return this;
        }

        public Builder setForegroundServiceBehavior(int behavior) {
            return this;
        }

        public Builder setExtras(Bundle extras) {
            if (extras != null) {
                made.extras = extras;
            }
            return this;
        }

        public Builder addExtras(Bundle extras) {
            if (extras != null) {
                made.extras.putAll(extras);
            }
            return this;
        }

        public Bundle getExtras() {
            return made.extras;
        }

        public Builder setContent(RemoteViews views) {
            made.contentView = views;
            return this;
        }

        public Builder setCustomContentView(RemoteViews views) {
            made.contentView = views;
            return this;
        }

        public Builder setCustomBigContentView(RemoteViews views) {
            made.bigContentView = views;
            return this;
        }

        public Builder addAction(int icon, CharSequence title, PendingIntent intent) {
            actions.add(new Action(icon, title, intent));
            return this;
        }

        public Builder addAction(Action action) {
            if (action != null) {
                actions.add(action);
            }
            return this;
        }

        public Builder setActions(Action... list) {
            actions.clear();
            for (Action action : list) {
                addAction(action);
            }
            return this;
        }

        public Builder setStyle(Style style) {
            this.style = style;
            return this;
        }

        public Notification build() {
            if (style != null) {
                if (style.bigTitle != null) {
                    made.title = style.bigTitle;
                }
                if (style.bigText != null) {
                    made.text = style.bigText;
                }
            }
            made.actions = actions.toArray(new Action[actions.size()]);
            if (made.title != null) {
                made.extras.putString(EXTRA_TITLE, made.title.toString());
            }
            if (made.text != null) {
                made.extras.putString(EXTRA_TEXT, made.text.toString());
            }
            return made;
        }

        @Deprecated
        public Notification getNotification() {
            return build();
        }
    }
}
