/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.net.Uri;
import java.util.ArrayList;
import java.util.List;

/** 주소를 미리 적어 둔 모양들에 맞춰 보고 번호를 돌려준다. "#"은 숫자, "*"는 아무 글자. */
public class UriMatcher {
    public static final int NO_MATCH = -1;

    private final int rootCode;
    private final ArrayList<String[]> patterns = new ArrayList<String[]>();
    private final ArrayList<Integer> codes = new ArrayList<Integer>();

    public UriMatcher(int code) {
        rootCode = code;
    }

    public void addURI(String authority, String path, int code) {
        if (code < 0) {
            throw new IllegalArgumentException("code " + code + " is invalid: it must be positive");
        }
        ArrayList<String> parts = new ArrayList<String>();
        parts.add(authority);
        if (path != null) {
            String[] pieces = path.split("/");
            for (int i = 0; i < pieces.length; i++) {
                if (pieces[i].length() > 0) {
                    parts.add(pieces[i]);
                }
            }
        }
        patterns.add(parts.toArray(new String[parts.size()]));
        codes.add(Integer.valueOf(code));
    }

    public int match(Uri uri) {
        List<String> segments = uri.getPathSegments();
        String authority = uri.getAuthority();
        if (segments.isEmpty() && authority == null) {
            return rootCode;
        }
        for (int i = 0; i < patterns.size(); i++) {
            String[] pattern = patterns.get(i);
            if (pattern.length != segments.size() + 1) {
                continue;
            }
            if (!"*".equals(pattern[0]) && !pattern[0].equals(authority)) {
                continue;
            }
            boolean same = true;
            for (int j = 1; same && j < pattern.length; j++) {
                String want = pattern[j];
                String have = segments.get(j - 1);
                if ("#".equals(want)) {
                    same = have.length() > 0;
                    for (int k = 0; same && k < have.length(); k++) {
                        same = have.charAt(k) >= '0' && have.charAt(k) <= '9';
                    }
                } else if (!"*".equals(want)) {
                    same = want.equals(have);
                }
            }
            if (same) {
                return codes.get(i).intValue();
            }
        }
        return NO_MATCH;
    }
}
