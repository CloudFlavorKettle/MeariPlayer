/*
 * 메아리 플레이어가 직접 쓴 파일. 공개된 API 설명에 맞춰 썼다.
 * AOSP의 것은 기계어 라이브러리(ICU)에 기대어 쓸 수 없다.
 */
package java.util;

import java.io.Serializable;

/**
 * 언어와 나라. 메아리는 언어에 따라 달라지는 일(숫자·날짜 표기 등)을 하지 않으므로, 이
 * 클래스는 이름을 담아 나르기만 한다. 기본값은 언제나 영어(미국)다.
 */
public final class Locale implements Cloneable, Serializable {
    private static final long serialVersionUID = 9149081749638150636L;

    public static final Locale ROOT = new Locale("", "");
    public static final Locale ENGLISH = new Locale("en", "");
    public static final Locale US = new Locale("en", "US");
    public static final Locale UK = new Locale("en", "GB");
    public static final Locale CANADA = new Locale("en", "CA");
    public static final Locale FRENCH = new Locale("fr", "");
    public static final Locale FRANCE = new Locale("fr", "FR");
    public static final Locale GERMAN = new Locale("de", "");
    public static final Locale GERMANY = new Locale("de", "DE");
    public static final Locale ITALIAN = new Locale("it", "");
    public static final Locale ITALY = new Locale("it", "IT");
    public static final Locale JAPANESE = new Locale("ja", "");
    public static final Locale JAPAN = new Locale("ja", "JP");
    public static final Locale KOREAN = new Locale("ko", "");
    public static final Locale KOREA = new Locale("ko", "KR");
    public static final Locale CHINESE = new Locale("zh", "");
    public static final Locale CHINA = new Locale("zh", "CN");

    private static Locale defaultLocale = US;

    private final String language;
    private final String country;
    private final String variant;

    public Locale(String language) {
        this(language, "", "");
    }

    public Locale(String language, String country) {
        this(language, country, "");
    }

    public Locale(String language, String country, String variant) {
        if (language == null || country == null || variant == null) {
            throw new NullPointerException();
        }
        this.language = language.toLowerCase();
        this.country = country.toUpperCase();
        this.variant = variant;
    }

    public static Locale getDefault() {
        return defaultLocale;
    }

    public static synchronized void setDefault(Locale locale) {
        if (locale == null) {
            throw new NullPointerException("locale == null");
        }
        defaultLocale = locale;
    }

    /** "ko-KR" 같은 꼬리표를 언어와 나라로. */
    public static Locale forLanguageTag(String tag) {
        if (tag == null) {
            throw new NullPointerException("languageTag == null");
        }
        int dash = tag.indexOf('-');
        if (dash < 0) {
            return new Locale(tag);
        }
        String rest = tag.substring(dash + 1);
        int next = rest.indexOf('-');
        return new Locale(tag.substring(0, dash), next < 0 ? rest : rest.substring(0, next));
    }

    public String toLanguageTag() {
        if (language.length() == 0) {
            return "und";
        }
        return country.length() == 0 ? language : language + "-" + country;
    }

    public String getLanguage() {
        return language;
    }

    public String getCountry() {
        return country;
    }

    public String getVariant() {
        return variant;
    }

    public String getDisplayLanguage() {
        return language;
    }

    /** 언어 이름을 그 언어로: 메아리는 언어 이름을 모른다 (적힌 글자 그대로). */
    public String getDisplayLanguage(Locale locale) {
        return language;
    }

    public String getDisplayCountry(Locale locale) {
        return country;
    }

    public String getDisplayName(Locale locale) {
        return toString();
    }

    public String getDisplayCountry() {
        return country;
    }

    public String getDisplayName() {
        return toString();
    }

    @Override
    public Object clone() {
        return this;
    }

    @Override
    public boolean equals(Object other) {
        if (!(other instanceof Locale)) {
            return false;
        }
        Locale o = (Locale) other;
        return language.equals(o.language) && country.equals(o.country)
                && variant.equals(o.variant);
    }

    @Override
    public int hashCode() {
        return language.hashCode() + country.hashCode() + variant.hashCode();
    }

    @Override
    public String toString() {
        StringBuilder out = new StringBuilder(language);
        if (country.length() > 0 || variant.length() > 0) {
            out.append('_').append(country);
        }
        if (variant.length() > 0) {
            out.append('_').append(variant);
        }
        return out.toString();
    }

    /** 글자 체계(Latn, Hang 등): 메아리의 Locale은 담지 않는다. */
    public String getScript() {
        return "";
    }
}
