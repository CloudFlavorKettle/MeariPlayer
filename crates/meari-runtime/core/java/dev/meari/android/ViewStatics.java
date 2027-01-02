/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 */
package dev.meari.android;

import android.util.Property;
import android.view.View;

/** View 클래스의 static 필드에 들어갈 값들. 런타임이 View를 처음 쓸 때 만들어 달라고 한다. */
public final class ViewStatics {
    private ViewStatics() {
    }

    /** 뷰의 모양 값 하나를 읽고 쓰는 것 (View.ALPHA 등). */
    public static Property<View, Float> property(final String name) {
        return new Property<View, Float>(Float.class, name) {
            public Float get(View view) {
                float value;
                if ("alpha".equals(name)) {
                    value = view.getAlpha();
                } else if ("translationX".equals(name)) {
                    value = view.getTranslationX();
                } else if ("translationY".equals(name)) {
                    value = view.getTranslationY();
                } else if ("translationZ".equals(name)) {
                    value = view.getTranslationZ();
                } else if ("x".equals(name)) {
                    value = view.getX();
                } else if ("y".equals(name)) {
                    value = view.getY();
                } else if ("z".equals(name)) {
                    value = view.getZ();
                } else if ("rotation".equals(name)) {
                    value = view.getRotation();
                } else if ("rotationX".equals(name)) {
                    value = view.getRotationX();
                } else if ("rotationY".equals(name)) {
                    value = view.getRotationY();
                } else if ("scaleX".equals(name)) {
                    value = view.getScaleX();
                } else {
                    value = view.getScaleY();
                }
                return Float.valueOf(value);
            }

            public void set(View view, Float boxed) {
                float value = boxed.floatValue();
                if ("alpha".equals(name)) {
                    view.setAlpha(value);
                } else if ("translationX".equals(name)) {
                    view.setTranslationX(value);
                } else if ("translationY".equals(name)) {
                    view.setTranslationY(value);
                } else if ("translationZ".equals(name)) {
                    view.setTranslationZ(value);
                } else if ("x".equals(name)) {
                    view.setX(value);
                } else if ("y".equals(name)) {
                    view.setY(value);
                } else if ("z".equals(name)) {
                    view.setZ(value);
                } else if ("rotation".equals(name)) {
                    view.setRotation(value);
                } else if ("rotationX".equals(name)) {
                    view.setRotationX(value);
                } else if ("rotationY".equals(name)) {
                    view.setRotationY(value);
                } else if ("scaleX".equals(name)) {
                    view.setScaleX(value);
                } else {
                    view.setScaleY(value);
                }
            }
        };
    }

    /** 상태 묶음 (View.ENABLED_STATE_SET 등): 안드로이드의 상태 속성 번호들. */
    public static int[] states(String name) {
        final int enabled = 0x0101009e;
        final int focused = 0x0101009c;
        final int selected = 0x010100a1;
        final int pressed = 0x010100a7;
        final int windowFocused = 0x0101009d;
        if ("EMPTY_STATE_SET".equals(name)) {
            return new int[0];
        }
        java.util.ArrayList<Integer> out = new java.util.ArrayList<Integer>();
        if (name.contains("PRESSED")) {
            out.add(Integer.valueOf(pressed));
        }
        if (name.contains("ENABLED")) {
            out.add(Integer.valueOf(enabled));
        }
        if (name.replace("WINDOW_FOCUSED", "").contains("FOCUSED")) {
            out.add(Integer.valueOf(focused));
        }
        if (name.contains("SELECTED")) {
            out.add(Integer.valueOf(selected));
        }
        if (name.contains("WINDOW_FOCUSED")) {
            out.add(Integer.valueOf(windowFocused));
        }
        int[] result = new int[out.size()];
        for (int i = 0; i < result.length; i++) {
            result[i] = out.get(i).intValue();
        }
        return result;
    }
}
