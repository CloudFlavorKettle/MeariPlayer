/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명에 맞춰 새로 썼다.
 * AOSP의 것은 기계어 라이브러리(ICU)에 기대어 쓸 수 없다.
 */
package java.text;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.RoundingMode;
import java.util.Currency;
import java.util.Locale;

/**
 * 숫자를 모양(pattern)에 맞춰 글로 쓰고, 글을 숫자로 읽는다. 모양의 예: "#,##0.00", "0.###",
 * "#,##0%", "\u00A4#,##0.00;(\u00A4#,##0.00)", "0.00E0".
 *
 * 자바와 다른 점: 숫자는 언제나 0~9로 쓴다. 지수 모양("E")은 정수 자릿수를 최소 자릿수에
 * 맞추는 단순한 방식만 있다. 모양의 글자 가운데 자릿수 맞춤("*")과 유효 숫자("@")는 없다.
 */
public class DecimalFormat extends NumberFormat {
    private static final long serialVersionUID = 864413376551465018L;

    private DecimalFormatSymbols symbols;
    private String positivePrefix = "";
    private String positiveSuffix = "";
    private String negativePrefix = "-";
    private String negativeSuffix = "";
    private boolean explicitNegative;
    private int groupingSize = 3;
    private int multiplier = 1;
    private boolean decimalSeparatorAlwaysShown;
    private boolean parseBigDecimal;
    private boolean exponent;
    private int minExponentDigits;
    private boolean currencyPattern;
    private RoundingMode roundingMode = RoundingMode.HALF_EVEN;

    public DecimalFormat() {
        this("#,##0.###", Locale.getDefault());
    }

    public DecimalFormat(String pattern) {
        this(pattern, Locale.getDefault());
    }

    public DecimalFormat(String pattern, DecimalFormatSymbols value) {
        this.symbols = (DecimalFormatSymbols) value.clone();
        applyPattern(pattern);
    }

    DecimalFormat(String pattern, Locale locale) {
        this.symbols = new DecimalFormatSymbols(locale);
        applyPattern(pattern);
    }

    // ---- 모양 읽기 ----

    public void applyLocalizedPattern(String pattern) {
        applyPattern(pattern);
    }

    public void applyPattern(String pattern) {
        if (pattern == null) {
            throw new NullPointerException("pattern == null");
        }
        // 양수용과 음수용을 나누는 ';' (따옴표 안의 것은 글자다).
        int split = -1;
        boolean quoted = false;
        for (int i = 0; i < pattern.length(); i++) {
            char c = pattern.charAt(i);
            if (c == '\'') {
                quoted = !quoted;
            } else if (c == ';' && !quoted) {
                split = i;
                break;
            }
        }
        String positive = split < 0 ? pattern : pattern.substring(0, split);
        String[] parts = affixes(positive);
        positivePrefix = parts[0];
        positiveSuffix = parts[2];
        readNumberPart(parts[1], pattern);
        multiplier = 1;
        String around = parts[0] + parts[2];
        if (around.indexOf('%') >= 0) {
            multiplier = 100;
        } else if (around.indexOf('\u2030') >= 0) {
            multiplier = 1000;
        }
        currencyPattern = rawHasCurrency(positive);
        if (split >= 0 && split + 1 < pattern.length()) {
            String[] negative = affixes(pattern.substring(split + 1));
            negativePrefix = negative[0];
            negativeSuffix = negative[2];
            explicitNegative = true;
        } else {
            negativePrefix = "-" + positivePrefix;
            negativeSuffix = positiveSuffix;
            explicitNegative = false;
        }
    }

    private static boolean rawHasCurrency(String pattern) {
        return pattern.indexOf('\u00A4') >= 0;
    }

    private static boolean isNumberChar(char c) {
        return c == '#' || c == '0' || c == ',' || c == '.' || c == 'E';
    }

    /** 모양 하나를 앞 글, 숫자 부분, 뒷글로 나눈다. 따옴표는 벗긴다. */
    private static String[] affixes(String pattern) {
        StringBuilder prefix = new StringBuilder();
        StringBuilder number = new StringBuilder();
        StringBuilder suffix = new StringBuilder();
        int phase = 0;
        boolean quoted = false;
        for (int i = 0; i < pattern.length(); i++) {
            char c = pattern.charAt(i);
            if (c == '\'') {
                if (i + 1 < pattern.length() && pattern.charAt(i + 1) == '\'') {
                    (phase == 0 ? prefix : suffix).append('\'');
                    i++;
                } else {
                    quoted = !quoted;
                }
                if (phase == 1) {
                    phase = 2;
                }
                continue;
            }
            if (!quoted && isNumberChar(c) && phase < 2 && !(c == 'E' && phase == 0)) {
                phase = 1;
                number.append(c);
            } else if (phase == 0) {
                prefix.append(c);
            } else {
                phase = 2;
                suffix.append(c);
            }
        }
        return new String[] {prefix.toString(), number.toString(), suffix.toString()};
    }

    private void readNumberPart(String number, String whole) {
        int e = number.indexOf('E');
        String mantissa = e < 0 ? number : number.substring(0, e);
        exponent = e >= 0;
        minExponentDigits = 0;
        if (exponent) {
            for (int i = e + 1; i < number.length(); i++) {
                if (number.charAt(i) == '0') {
                    minExponentDigits++;
                } else {
                    throw new IllegalArgumentException("Malformed exponential pattern \"" + whole
                            + "\"");
                }
            }
            if (minExponentDigits == 0) {
                throw new IllegalArgumentException("Malformed exponential pattern \"" + whole
                        + "\"");
            }
        }
        int dot = mantissa.indexOf('.');
        if (dot >= 0 && mantissa.indexOf('.', dot + 1) >= 0) {
            throw new IllegalArgumentException("Multiple decimal separators in pattern \""
                    + whole + "\"");
        }
        String integer = dot < 0 ? mantissa : mantissa.substring(0, dot);
        String fraction = dot < 0 ? "" : mantissa.substring(dot + 1);
        int minInt = 0;
        int intDigits = 0;
        int lastComma = -1;
        for (int i = 0; i < integer.length(); i++) {
            char c = integer.charAt(i);
            if (c == '0') {
                minInt++;
                intDigits++;
            } else if (c == '#') {
                if (minInt > 0) {
                    throw new IllegalArgumentException("Unexpected '#' in pattern \"" + whole
                            + "\"");
                }
                intDigits++;
            } else if (c == ',') {
                lastComma = i;
            }
        }
        // "#.##"처럼 0이 하나도 없어도 소수점 앞에는 한 자리를 쓴다 (자바와 같다).
        if (minInt == 0 && intDigits > 0 && dot >= 0 && !exponent) {
            minInt = 1;
        }
        int minFrac = 0;
        int maxFrac = 0;
        for (int i = 0; i < fraction.length(); i++) {
            char c = fraction.charAt(i);
            if (c == '0') {
                if (maxFrac > minFrac) {
                    throw new IllegalArgumentException("Unexpected '0' in pattern \"" + whole
                            + "\"");
                }
                minFrac++;
                maxFrac++;
            } else if (c == '#') {
                maxFrac++;
            } else {
                throw new IllegalArgumentException("Malformed pattern \"" + whole + "\"");
            }
        }
        if (lastComma >= 0) {
            groupingSize = integer.length() - lastComma - 1;
            super.setGroupingUsed(groupingSize > 0);
        } else {
            super.setGroupingUsed(false);
        }
        decimalSeparatorAlwaysShown = dot >= 0 && maxFrac == 0;
        super.setMaximumIntegerDigits(exponent ? Math.max(intDigits, 1) : 2000000000);
        super.setMinimumIntegerDigits(minInt);
        super.setMaximumFractionDigits(maxFrac);
        super.setMinimumFractionDigits(minFrac);
    }

    public String toPattern() {
        StringBuilder out = new StringBuilder();
        StringBuilder number = new StringBuilder();
        int minInt = getMinimumIntegerDigits();
        int shown = Math.max(minInt, isGroupingUsed() ? groupingSize + 1 : 1);
        for (int i = shown; i > 0; i--) {
            number.append(i <= minInt ? '0' : '#');
            if (isGroupingUsed() && i > 1 && (i - 1) % groupingSize == 0) {
                number.append(',');
            }
        }
        if (getMaximumFractionDigits() > 0 || decimalSeparatorAlwaysShown) {
            number.append('.');
        }
        for (int i = 0; i < getMaximumFractionDigits(); i++) {
            number.append(i < getMinimumFractionDigits() ? '0' : '#');
        }
        if (exponent) {
            number.append('E');
            for (int i = 0; i < minExponentDigits; i++) {
                number.append('0');
            }
        }
        out.append(positivePrefix).append(number).append(positiveSuffix);
        if (explicitNegative) {
            out.append(';').append(negativePrefix).append(number).append(negativeSuffix);
        }
        return out.toString();
    }

    public String toLocalizedPattern() {
        return toPattern();
    }

    // ---- 쓰기 ----

    /** 앞뒤 글의 돈 기호 자리(\u00A4)를 기호로 바꾼다. */
    private String affix(String text) {
        if (text.indexOf('\u00A4') < 0) {
            return text;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c != '\u00A4') {
                out.append(c);
            } else if (i + 1 < text.length() && text.charAt(i + 1) == '\u00A4') {
                out.append(symbols.getInternationalCurrencySymbol());
                i++;
            } else {
                out.append(symbols.getCurrencySymbol());
            }
        }
        return out.toString();
    }

    @Override
    public StringBuffer format(double value, StringBuffer buffer, FieldPosition position) {
        if (Double.isNaN(value)) {
            return buffer.append(symbols.getNaN());
        }
        boolean negative = value < 0 || (value == 0 && 1 / value < 0);
        if (Double.isInfinite(value)) {
            buffer.append(affix(negative ? negativePrefix : positivePrefix));
            buffer.append(symbols.getInfinity());
            return buffer.append(affix(negative ? negativeSuffix : positiveSuffix));
        }
        // 실수가 실제로 담고 있는 값 그대로를 반올림한다 (2.675는 사실 2.67499…라서 2.67이 된다).
        // 백분율 등의 곱은 자바처럼 실수인 채로 한다.
        return write(new BigDecimal(Math.abs(value) * multiplier), negative, buffer);
    }

    @Override
    public StringBuffer format(long value, StringBuffer buffer, FieldPosition position) {
        return write(times(new BigDecimal(value).abs()), value < 0, buffer);
    }

    @Override
    public final StringBuffer format(Object object, StringBuffer buffer, FieldPosition position) {
        if (object instanceof BigInteger) {
            BigInteger value = (BigInteger) object;
            return write(times(new BigDecimal(value.abs())), value.signum() < 0, buffer);
        }
        if (object instanceof BigDecimal) {
            BigDecimal value = (BigDecimal) object;
            return write(times(value.abs()), value.signum() < 0, buffer);
        }
        return super.format(object, buffer, position);
    }

    private BigDecimal times(BigDecimal value) {
        return multiplier == 1 ? value : value.multiply(new BigDecimal(multiplier));
    }

    /** 0 이상인 값(곱할 것은 이미 곱한 값)을 쓴다. */
    private StringBuffer write(BigDecimal value, boolean negative, StringBuffer buffer) {
        int power = 0;
        if (exponent && value.signum() != 0) {
            // 정수 자릿수가 최소 자릿수(없으면 1)가 되게 소수점을 옮긴다.
            int wanted = Math.max(getMinimumIntegerDigits(), 1);
            int digitsBeforePoint = value.precision() - value.scale();
            power = digitsBeforePoint - wanted;
            value = value.movePointLeft(power);
        }
        BigDecimal rounded = value.setScale(getMaximumFractionDigits(), roundingMode);
        if (exponent && rounded.signum() != 0
                && rounded.precision() - rounded.scale() > Math.max(getMinimumIntegerDigits(), 1)) {
            // 반올림으로 자리가 하나 늘었다 (9.995 → 10.00): 소수점을 한 칸 더 옮긴다.
            power++;
            rounded = value.movePointLeft(1).setScale(getMaximumFractionDigits(), roundingMode);
        }
        String plain = rounded.toPlainString();
        int dot = plain.indexOf('.');
        String integer = dot < 0 ? plain : plain.substring(0, dot);
        String fraction = dot < 0 ? "" : plain.substring(dot + 1);
        // 남는 0을 떼되 최소 소수 자릿수는 남긴다.
        int keep = fraction.length();
        while (keep > getMinimumFractionDigits() && fraction.charAt(keep - 1) == '0') {
            keep--;
        }
        fraction = fraction.substring(0, keep);
        // 정수 부분: 앞의 0을 떼고 최소 자릿수만큼 0을 채운다.
        int start = 0;
        while (start < integer.length() - 1 && integer.charAt(start) == '0') {
            start++;
        }
        integer = integer.substring(start);
        if (integer.equals("0") && getMinimumIntegerDigits() == 0 && fraction.length() > 0) {
            integer = "";
        }
        StringBuilder digits = new StringBuilder(integer);
        while (digits.length() < getMinimumIntegerDigits()) {
            digits.insert(0, '0');
        }
        if (!exponent && digits.length() > getMaximumIntegerDigits()) {
            digits.delete(0, digits.length() - getMaximumIntegerDigits());
        }

        buffer.append(affix(negative ? negativePrefix : positivePrefix));
        int length = digits.length();
        for (int i = 0; i < length; i++) {
            buffer.append(digits.charAt(i));
            int left = length - i - 1;
            if (isGroupingUsed() && groupingSize > 0 && left > 0 && left % groupingSize == 0) {
                buffer.append(symbols.getGroupingSeparator());
            }
        }
        if (fraction.length() > 0 || decimalSeparatorAlwaysShown) {
            buffer.append(currencyPattern ? symbols.getMonetaryDecimalSeparator()
                    : symbols.getDecimalSeparator());
            buffer.append(fraction);
        }
        if (exponent) {
            buffer.append(symbols.getExponentSeparator());
            if (power < 0) {
                buffer.append(symbols.getMinusSign());
            }
            String text = Integer.toString(Math.abs(power));
            for (int i = text.length(); i < minExponentDigits; i++) {
                buffer.append('0');
            }
            buffer.append(text);
        }
        return buffer.append(affix(negative ? negativeSuffix : positiveSuffix));
    }

    // ---- 읽기 ----

    @Override
    public Number parse(String string, ParsePosition position) {
        int start = position.getIndex();
        int at = start;
        String posPrefix = affix(positivePrefix);
        String negPrefix = affix(negativePrefix);
        boolean negative = false;
        // 더 긴 쪽부터 맞춰 본다 ("-$"와 "$").
        if (negPrefix.length() > posPrefix.length() && string.startsWith(negPrefix, at)) {
            negative = true;
            at += negPrefix.length();
        } else if (string.startsWith(posPrefix, at)) {
            at += posPrefix.length();
        } else if (string.startsWith(negPrefix, at)) {
            negative = true;
            at += negPrefix.length();
        } else {
            position.setErrorIndex(start);
            return null;
        }
        String word = symbols.getInfinity();
        if (string.startsWith(word, at)) {
            position.setIndex(at + word.length());
            return Double.valueOf(negative ? Double.NEGATIVE_INFINITY : Double.POSITIVE_INFINITY);
        }
        if (string.startsWith(symbols.getNaN(), at)) {
            position.setIndex(at + symbols.getNaN().length());
            return Double.valueOf(Double.NaN);
        }
        StringBuilder digits = new StringBuilder();
        boolean sawDigit = false;
        boolean sawDot = false;
        char grouping = symbols.getGroupingSeparator();
        char decimal = symbols.getDecimalSeparator();
        while (at < string.length()) {
            char c = string.charAt(at);
            if (c >= '0' && c <= '9') {
                digits.append(c);
                sawDigit = true;
            } else if (c == grouping && isGroupingUsed() && !sawDot && sawDigit) {
                // 묶음 표시는 건너뛴다.
            } else if (c == decimal && !sawDot && !isParseIntegerOnly()) {
                digits.append('.');
                sawDot = true;
            } else {
                break;
            }
            at++;
        }
        if (!sawDigit) {
            position.setErrorIndex(at);
            return null;
        }
        // 지수: "E", 부호, 숫자.
        String separator = symbols.getExponentSeparator();
        if (string.startsWith(separator, at)) {
            int e = at + separator.length();
            StringBuilder power = new StringBuilder();
            if (e < string.length() && (string.charAt(e) == '-' || string.charAt(e) == '+')) {
                power.append(string.charAt(e));
                e++;
            }
            int from = e;
            while (e < string.length() && string.charAt(e) >= '0' && string.charAt(e) <= '9') {
                power.append(string.charAt(e));
                e++;
            }
            if (e > from) {
                digits.append('E').append(power);
                at = e;
            }
        }
        String suffix = affix(negative ? negativeSuffix : positiveSuffix);
        if (string.startsWith(suffix, at)) {
            at += suffix.length();
        } else if (suffix.length() > 0 && explicitNegative && negative) {
            position.setErrorIndex(at);
            return null;
        }
        position.setIndex(at);

        BigDecimal value;
        try {
            value = new BigDecimal(digits.toString());
        } catch (NumberFormatException e) {
            position.setIndex(start);
            position.setErrorIndex(start);
            return null;
        }
        if (multiplier != 1) {
            value = value.divide(new BigDecimal(multiplier));
        }
        if (negative) {
            value = value.negate();
        }
        if (parseBigDecimal) {
            return value;
        }
        // 정수이고 long에 들어가면 Long, 아니면 Double (자바와 같다).
        if (value.signum() == 0) {
            return negative ? (Number) Double.valueOf(-0.0) : (Number) Long.valueOf(0);
        }
        if (value.scale() <= 0 || value.stripTrailingZeros().scale() <= 0) {
            BigInteger whole = value.toBigInteger();
            if (whole.bitLength() < 64) {
                return Long.valueOf(whole.longValue());
            }
        }
        return Double.valueOf(value.doubleValue());
    }

    // ---- 설정 ----

    public DecimalFormatSymbols getDecimalFormatSymbols() {
        return (DecimalFormatSymbols) symbols.clone();
    }

    public void setDecimalFormatSymbols(DecimalFormatSymbols value) {
        if (value != null) {
            symbols = (DecimalFormatSymbols) value.clone();
        }
    }

    @Override
    public Currency getCurrency() {
        return symbols.getCurrency();
    }

    @Override
    public void setCurrency(Currency currency) {
        symbols.setCurrency(currency);
    }

    public int getGroupingSize() {
        return groupingSize;
    }

    public void setGroupingSize(int value) {
        groupingSize = value;
    }

    public int getMultiplier() {
        return multiplier;
    }

    public void setMultiplier(int value) {
        multiplier = value;
    }

    public String getNegativePrefix() {
        return negativePrefix;
    }

    public void setNegativePrefix(String value) {
        negativePrefix = value;
        explicitNegative = true;
    }

    public String getNegativeSuffix() {
        return negativeSuffix;
    }

    public void setNegativeSuffix(String value) {
        negativeSuffix = value;
        explicitNegative = true;
    }

    public String getPositivePrefix() {
        return positivePrefix;
    }

    public void setPositivePrefix(String value) {
        positivePrefix = value;
    }

    public String getPositiveSuffix() {
        return positiveSuffix;
    }

    public void setPositiveSuffix(String value) {
        positiveSuffix = value;
    }

    public boolean isDecimalSeparatorAlwaysShown() {
        return decimalSeparatorAlwaysShown;
    }

    public void setDecimalSeparatorAlwaysShown(boolean value) {
        decimalSeparatorAlwaysShown = value;
    }

    public boolean isParseBigDecimal() {
        return parseBigDecimal;
    }

    public void setParseBigDecimal(boolean newValue) {
        parseBigDecimal = newValue;
    }

    @Override
    public RoundingMode getRoundingMode() {
        return roundingMode;
    }

    @Override
    public void setRoundingMode(RoundingMode roundingMode) {
        if (roundingMode == null) {
            throw new NullPointerException("roundingMode == null");
        }
        this.roundingMode = roundingMode;
    }

    @Override
    public Object clone() {
        DecimalFormat clone = (DecimalFormat) super.clone();
        clone.symbols = (DecimalFormatSymbols) symbols.clone();
        return clone;
    }

    @Override
    public boolean equals(Object object) {
        if (this == object) {
            return true;
        }
        if (!(object instanceof DecimalFormat)) {
            return false;
        }
        DecimalFormat other = (DecimalFormat) object;
        return toPattern().equals(other.toPattern()) && symbols.equals(other.symbols)
                && roundingMode == other.roundingMode && multiplier == other.multiplier;
    }

    @Override
    public int hashCode() {
        return toPattern().hashCode();
    }
}
