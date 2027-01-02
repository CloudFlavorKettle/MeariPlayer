/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.format;

import android.content.Context;

/** 파일 크기와 인터넷 주소를 읽기 좋은 글로. 단위는 영어(B, kB, MB, …)이고 1000씩 나눈다. */
public final class Formatter {
    private Formatter() {
    }

    public static String formatFileSize(Context context, long sizeBytes) {
        return format(sizeBytes, false);
    }

    public static String formatShortFileSize(Context context, long sizeBytes) {
        return format(sizeBytes, true);
    }

    private static String format(long sizeBytes, boolean shorter) {
        String[] units = {"B", "kB", "MB", "GB", "TB", "PB"};
        double value = Math.abs((double) sizeBytes);
        int unit = 0;
        while (value > 900 && unit < units.length - 1) {
            value /= 1000;
            unit++;
        }
        String number;
        if (unit == 0 || value >= 100) {
            number = String.format("%.0f", value);
        } else if (value >= 10 || shorter) {
            number = String.format(shorter && value >= 10 ? "%.0f" : "%.1f", value);
        } else {
            number = String.format("%.2f", value);
        }
        return (sizeBytes < 0 ? "-" : "") + number + " " + units[unit];
    }

    @Deprecated
    public static String formatIpAddress(int ipv4Address) {
        return (ipv4Address & 0xff) + "." + ((ipv4Address >> 8) & 0xff) + "."
                + ((ipv4Address >> 16) & 0xff) + "." + ((ipv4Address >>> 24) & 0xff);
    }
}
