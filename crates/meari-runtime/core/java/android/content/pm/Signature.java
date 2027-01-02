/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import java.util.Arrays;

/** 앱에 붙은 서명. 메아리는 서명을 확인하지 않으므로 바이트들을 담기만 한다. */
public class Signature {
    private final byte[] signature;

    public Signature(byte[] signature) {
        this.signature = signature.clone();
    }

    public Signature(String text) {
        int n = text.length() / 2;
        signature = new byte[n];
        for (int i = 0; i < n; i++) {
            signature[i] = (byte) Integer.parseInt(text.substring(i * 2, i * 2 + 2), 16);
        }
    }

    public byte[] toByteArray() {
        return signature.clone();
    }

    public char[] toChars() {
        return toCharsString().toCharArray();
    }

    public String toCharsString() {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < signature.length; i++) {
            int v = signature[i] & 0xff;
            out.append(Character.forDigit(v >> 4, 16)).append(Character.forDigit(v & 15, 16));
        }
        return out.toString();
    }

    @Override
    public boolean equals(Object obj) {
        return obj instanceof Signature && Arrays.equals(signature, ((Signature) obj).signature);
    }

    @Override
    public int hashCode() {
        return Arrays.hashCode(signature);
    }
}
