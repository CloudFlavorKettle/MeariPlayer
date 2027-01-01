/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명에 맞춰 새로 썼다.
 * AOSP의 것은 기계어 라이브러리(ICU)에 기대어 쓸 수 없다.
 */
package java.util;

import java.io.Serializable;

/** 돈의 단위. 메아리가 아는 것은 몇 나라뿐이고, 모르는 곳은 "XXX"(단위 없음)다. */
public final class Currency implements Serializable {
    private static final long serialVersionUID = -158308464356906721L;

    // 나라, 단위, 기호, 소수 자릿수.
    private static final String[][] KNOWN = {
        {"US", "USD", "$", "2"}, {"KR", "KRW", "\u20A9", "0"}, {"JP", "JPY", "\u00A5", "0"},
        {"GB", "GBP", "\u00A3", "2"}, {"CN", "CNY", "CN\u00A5", "2"}, {"CA", "CAD", "CA$", "2"},
        {"DE", "EUR", "\u20AC", "2"}, {"FR", "EUR", "\u20AC", "2"}, {"IT", "EUR", "\u20AC", "2"},
        {"ES", "EUR", "\u20AC", "2"}, {"IN", "INR", "\u20B9", "2"}, {"BR", "BRL", "R$", "2"},
        {"RU", "RUB", "\u20BD", "2"}, {"AU", "AUD", "A$", "2"}, {"", "XXX", "\u00A4", "-1"},
    };

    private final String code;
    private final String symbol;
    private final int digits;

    private Currency(String[] row) {
        this.code = row[1];
        this.symbol = row[2];
        this.digits = Integer.parseInt(row[3]);
    }

    public static Currency getInstance(String currencyCode) {
        for (int i = 0; i < KNOWN.length; i++) {
            if (KNOWN[i][1].equals(currencyCode)) {
                return new Currency(KNOWN[i]);
            }
        }
        if (currencyCode == null) {
            throw new NullPointerException("currencyCode == null");
        }
        if (currencyCode.length() != 3) {
            throw new IllegalArgumentException("Unsupported ISO 4217 currency code: "
                    + currencyCode);
        }
        return new Currency(new String[] {"", currencyCode, currencyCode, "2"});
    }

    public static Currency getInstance(Locale locale) {
        if (locale == null) {
            throw new NullPointerException("locale == null");
        }
        String country = locale.getCountry();
        if (country.length() == 0) {
            throw new IllegalArgumentException("Unsupported ISO 3166 country: " + locale);
        }
        for (int i = 0; i < KNOWN.length; i++) {
            if (KNOWN[i][0].equals(country)) {
                return new Currency(KNOWN[i]);
            }
        }
        return getInstance("XXX");
    }

    public String getCurrencyCode() {
        return code;
    }

    public String getDisplayName() {
        return code;
    }

    public String getDisplayName(Locale locale) {
        return code;
    }

    public String getSymbol() {
        return symbol;
    }

    public String getSymbol(Locale locale) {
        return symbol;
    }

    public int getDefaultFractionDigits() {
        return digits;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Currency && code.equals(((Currency) other).code);
    }

    @Override
    public int hashCode() {
        return code.hashCode();
    }

    @Override
    public String toString() {
        return code;
    }
}
