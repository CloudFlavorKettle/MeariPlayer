/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 뷰의 상태 묶음(눌림, 켜짐 등)을 견주는 셈. */
public class StateSet {
    public static final int[] WILD_CARD = new int[0];
    public static final int[] NOTHING = new int[] {0};

    public static boolean isWildCard(int[] stateSetOrSpec) {
        return stateSetOrSpec.length == 0 || stateSetOrSpec[0] == 0;
    }

    /** 조건(양수는 있어야 하는 상태, 음수는 없어야 하는 상태)이 상태 묶음에 맞는가. */
    public static boolean stateSetMatches(int[] stateSpec, int[] stateSet) {
        if (stateSet == null) {
            return stateSpec == null || isWildCard(stateSpec);
        }
        for (int i = 0; i < stateSpec.length; i++) {
            int wanted = stateSpec[i];
            if (wanted == 0) {
                return true;
            }
            boolean must = wanted > 0;
            int state = must ? wanted : -wanted;
            boolean found = false;
            for (int j = 0; j < stateSet.length && stateSet[j] != 0; j++) {
                if (stateSet[j] == state) {
                    found = true;
                    break;
                }
            }
            if (found != must) {
                return false;
            }
        }
        return true;
    }

    public static boolean stateSetMatches(int[] stateSpec, int state) {
        for (int i = 0; i < stateSpec.length; i++) {
            int wanted = stateSpec[i];
            if (wanted == 0) {
                return true;
            }
            if (wanted > 0) {
                if (state != wanted) {
                    return false;
                }
            } else if (state == -wanted) {
                return false;
            }
        }
        return true;
    }

    public static int[] trimStateSet(int[] states, int newSize) {
        if (states.length == newSize) {
            return states;
        }
        int[] trimmed = new int[newSize];
        System.arraycopy(states, 0, trimmed, 0, newSize);
        return trimmed;
    }
}
