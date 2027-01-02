/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import android.util.Property;
import android.view.View;
import dev.meari.android.Host;
import java.lang.reflect.Method;

/**
 * 객체의 값 하나(이름으로 가리킨다)를 시간에 따라 바꿔 가는 것. 뷰의 흔한 값(alpha, translationX
 * 등)은 바로 넣고, 그 밖의 이름은 대상의 setter(setXxx)를 찾아 부른다.
 */
public final class ObjectAnimator extends ValueAnimator {
    private Object target;
    /** 이름마다 찾아 둔 setter. 못 찾은 것은 null로 두고 한 번만 알린다. */
    private Method[] setters;

    public ObjectAnimator() {
    }

    private ObjectAnimator(Object target) {
        this.target = target;
    }

    public static ObjectAnimator ofFloat(Object target, String propertyName, float... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(PropertyValuesHolder.ofFloat(propertyName, values));
        return animator;
    }

    public static <T> ObjectAnimator ofFloat(T target, Property<T, Float> property,
            float... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(PropertyValuesHolder.ofFloat(property, values));
        return animator;
    }

    public static ObjectAnimator ofInt(Object target, String propertyName, int... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(PropertyValuesHolder.ofInt(propertyName, values));
        return animator;
    }

    public static <T> ObjectAnimator ofInt(T target, Property<T, Integer> property,
            int... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(PropertyValuesHolder.ofInt(property, values));
        return animator;
    }

    public static ObjectAnimator ofArgb(Object target, String propertyName, int... values) {
        ObjectAnimator animator = ofInt(target, propertyName, values);
        animator.setEvaluator(ArgbEvaluator.getInstance());
        return animator;
    }

    public static ObjectAnimator ofObject(Object target, String propertyName,
            TypeEvaluator evaluator, Object... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(PropertyValuesHolder.ofObject(propertyName, evaluator, values));
        return animator;
    }

    public static ObjectAnimator ofPropertyValuesHolder(Object target,
            PropertyValuesHolder... values) {
        ObjectAnimator animator = new ObjectAnimator(target);
        animator.setValues(values);
        return animator;
    }

    public void setPropertyName(String propertyName) {
        if (holders.length > 0) {
            holders[0].setPropertyName(propertyName);
        }
        setters = null;
    }

    public String getPropertyName() {
        return holders.length > 0 ? holders[0].name : null;
    }

    public void setProperty(Property property) {
        if (holders.length > 0) {
            holders[0].setProperty(property);
            holders[0].setPropertyName(property.getName());
        }
    }

    public Object getTarget() {
        return target;
    }

    public void setTarget(Object target) {
        if (this.target != target) {
            this.target = target;
            setters = null;
        }
    }

    public void setAutoCancel(boolean cancel) {
    }

    public ObjectAnimator setDuration(long duration) {
        super.setDuration(duration);
        return this;
    }

    public ObjectAnimator clone() {
        return (ObjectAnimator) super.clone();
    }

    void animateValue(float fraction) {
        if (target == null) {
            return;
        }
        if (setters == null) {
            setters = new Method[holders.length];
        }
        for (int i = 0; i < holders.length; i++) {
            PropertyValuesHolder holder = holders[i];
            Object value = holder.current;
            if (value == null) {
                continue;
            }
            if (holder.property != null) {
                holder.property.set(target, value);
            } else if (!(target instanceof View && value instanceof Float
                    && setOnView((View) target, holder.name, ((Float) value).floatValue()))) {
                setByName(i, holder, value);
            }
        }
    }

    /** 뷰의 흔한 값이면 바로 넣는다. 아는 이름이 아니면 false. */
    static boolean setOnView(View view, String name, float value) {
        if ("alpha".equals(name)) {
            view.setAlpha(value);
        } else if ("translationX".equals(name)) {
            view.setTranslationX(value);
        } else if ("translationY".equals(name)) {
            view.setTranslationY(value);
        } else if ("scaleX".equals(name)) {
            view.setScaleX(value);
        } else if ("scaleY".equals(name)) {
            view.setScaleY(value);
        } else if ("rotation".equals(name)) {
            view.setRotation(value);
        } else if ("x".equals(name)) {
            view.setX(value);
        } else if ("y".equals(name)) {
            view.setY(value);
        } else {
            return false;
        }
        return true;
    }

    private void setByName(int index, PropertyValuesHolder holder, Object value) {
        if (holder.name == null || holder.name.length() == 0) {
            return;
        }
        if (setters[index] == null) {
            String setter = "set" + Character.toUpperCase(holder.name.charAt(0))
                    + holder.name.substring(1);
            Class<?>[] wanted;
            if (value instanceof Float) {
                wanted = new Class<?>[] {float.class, Float.class, double.class, int.class};
            } else if (value instanceof Integer) {
                wanted = new Class<?>[] {int.class, Integer.class, float.class, double.class};
            } else {
                wanted = new Class<?>[] {value.getClass(), Object.class};
            }
            for (int i = 0; i < wanted.length && setters[index] == null; i++) {
                try {
                    setters[index] = target.getClass().getMethod(setter, wanted[i]);
                } catch (NoSuchMethodException e) {
                    // 다음 꼴을 찾아본다.
                }
            }
            if (setters[index] == null) {
                Host.notice("ObjectAnimator: " + target.getClass().getName() + "." + setter);
                // 다시 찾지 않게 이름을 비운다.
                holder.name = "";
                return;
            }
        }
        Method method = setters[index];
        Class<?> type = method.getParameterTypes()[0];
        Object argument = value;
        if (value instanceof Number) {
            Number number = (Number) value;
            if (type == float.class || type == Float.class) {
                argument = Float.valueOf(number.floatValue());
            } else if (type == int.class || type == Integer.class) {
                argument = Integer.valueOf(number.intValue());
            } else if (type == double.class) {
                argument = Double.valueOf(number.doubleValue());
            }
        }
        try {
            method.invoke(target, argument);
        } catch (IllegalAccessException e) {
            Host.notice("ObjectAnimator: " + method.getName());
        } catch (java.lang.reflect.InvocationTargetException e) {
            Throwable cause = e.getCause();
            if (cause instanceof RuntimeException) {
                throw (RuntimeException) cause;
            }
            throw new RuntimeException(cause);
        }
    }
}
