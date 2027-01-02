/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

import java.util.HashMap;

/** 파일 이름의 끝(확장자)과 내용의 종류(MIME) 사이의 표. 흔한 것 몇십 가지만 안다. */
public class MimeTypeMap {
    private static final MimeTypeMap SINGLETON = new MimeTypeMap();

    private final HashMap<String, String> toType = new HashMap<String, String>();
    private final HashMap<String, String> toExtension = new HashMap<String, String>();

    private MimeTypeMap() {
        String[] pairs = {
            "txt", "text/plain", "htm", "text/html", "html", "text/html", "css", "text/css",
            "csv", "text/csv", "md", "text/markdown", "xml", "text/xml", "js", "text/javascript",
            "json", "application/json", "pdf", "application/pdf", "zip", "application/zip",
            "apk", "application/vnd.android.package-archive", "rtf", "text/rtf",
            "png", "image/png", "jpg", "image/jpeg", "jpeg", "image/jpeg", "gif", "image/gif",
            "bmp", "image/bmp", "webp", "image/webp", "svg", "image/svg+xml", "ico", "image/x-icon",
            "mp3", "audio/mpeg", "ogg", "audio/ogg", "oga", "audio/ogg", "wav", "audio/x-wav",
            "m4a", "audio/mp4", "flac", "audio/flac", "mid", "audio/midi", "aac", "audio/aac",
            "mp4", "video/mp4", "m4v", "video/mp4", "webm", "video/webm", "mkv", "video/x-matroska",
            "3gp", "video/3gpp", "avi", "video/x-msvideo", "mov", "video/quicktime",
            "doc", "application/msword", "xls", "application/vnd.ms-excel",
            "ppt", "application/vnd.ms-powerpoint", "ics", "text/calendar", "vcf", "text/x-vcard",
        };
        for (int i = 0; i < pairs.length; i += 2) {
            toType.put(pairs[i], pairs[i + 1]);
            if (!toExtension.containsKey(pairs[i + 1])) {
                toExtension.put(pairs[i + 1], pairs[i]);
            }
        }
    }

    public static MimeTypeMap getSingleton() {
        return SINGLETON;
    }

    /** 주소 끝의 확장자 (물음표·샵 뒤는 버린다). 없으면 빈 글. */
    public static String getFileExtensionFromUrl(String url) {
        if (url == null || url.length() == 0) {
            return "";
        }
        int cut = url.lastIndexOf('#');
        if (cut > 0) {
            url = url.substring(0, cut);
        }
        cut = url.lastIndexOf('?');
        if (cut > 0) {
            url = url.substring(0, cut);
        }
        int slash = url.lastIndexOf('/');
        String name = slash >= 0 ? url.substring(slash + 1) : url;
        int dot = name.lastIndexOf('.');
        if (name.length() == 0 || dot < 0) {
            return "";
        }
        String extension = name.substring(dot + 1);
        for (int i = 0; i < extension.length(); i++) {
            char c = extension.charAt(i);
            if (!Character.isLetterOrDigit(c) && c != '_' && c != '-') {
                return "";
            }
        }
        return extension;
    }

    public boolean hasMimeType(String mimeType) {
        return mimeType != null && toExtension.containsKey(mimeType);
    }

    public String getMimeTypeFromExtension(String extension) {
        return extension == null ? null : toType.get(extension.toLowerCase());
    }

    public boolean hasExtension(String extension) {
        return extension != null && toType.containsKey(extension.toLowerCase());
    }

    public String getExtensionFromMimeType(String mimeType) {
        return mimeType == null ? null : toExtension.get(mimeType);
    }
}
