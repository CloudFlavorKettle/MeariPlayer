/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import android.util.Property;

/** 이름 붙은 값 하나가 지나갈 길: 값들과 그 사이를 셈하는 방법. */
public class PropertyValuesHolder implements Cloneable {
    String name;
    Property property;
    /** 지나갈 값들 (Float 또는 Integer 또는 앱의 객체). 하나뿐이면 지금 값에서 그 값으로 간다. */
    Object[] values;
    TypeEvaluator evaluator;
    /** 0 실수, 1 정수, 2 그 밖. */
    int kind;
    Object current;

    private PropertyValuesHolder(String name, Property property) {
        this.name = name;
        this.property = property;
    }

    public static PropertyValuesHolder ofFloat(String propertyName, float... values) {
        PropertyValuesHolder holder = new PropertyValuesHolder(propertyName, null);
        holder.setFloatValues(values);
        return holder;
    }

    public static PropertyValuesHolder ofFloat(Property<?, Float> property, float... values) {
        PropertyValuesHolder holder = new PropertyValuesHolder(property.getName(), property);
        holder.setFloatValues(values);
        return holder;
    }

    public static PropertyValuesHolder ofInt(String propertyName, int... values) {
        PropertyValuesHolder holder = new PropertyValuesHolder(propertyName, null);
        holder.setIntValues(values);
        return holder;
    }

    public static PropertyValuesHolder ofInt(Property<?, Integer> property, int... values) {
        PropertyValuesHolder holder = new PropertyValuesHolder(property.getName(), property);
        holder.setIntValues(values);
        return holder;
    }

    public static PropertyValuesHolder ofObject(String propertyName, TypeEvaluator evaluator,
            Object... values) {
        PropertyValuesHolder holder = new PropertyValuesHolder(propertyName, null);
        holder.setObjectValues(values);
        holder.evaluator = evaluator;
        return holder;
    }

    public void setFloatValues(float... values) {
        this.values = new Object[values.length];
        for (int i = 0; i < values.length; i++) {
            this.values[i] = Float.valueOf(values[i]);
        }
        kind = 0;
    }

    public void setIntValues(int... values) {
        this.values = new Object[values.length];
        for (int i = 0; i < values.length; i++) {
            this.values[i] = Integer.valueOf(values[i]);
        }
        kind = 1;
    }

    public void setObjectValues(Object... values) {
        this.values = values.clone();
        kind = 2;
    }

    public void setEvaluator(TypeEvaluator evaluator) {
        this.evaluator = evaluator;
    }

    public void setPropertyName(String propertyName) {
        name = propertyName;
    }

    public void setProperty(Property property) {
        this.property = property;
    }

    public String getPropertyName() {
        return name;
    }

    public PropertyValuesHolder clone() {
        try {
            return (PropertyValuesHolder) super.clone();
        } catch (CloneNotSupportedException e) {
            throw new AssertionError();
        }
    }

    /** 길의 fraction(0~1, 넘을 수도 있다) 자리의 값을 셈해 둔다. */
    void calculate(float fraction) {
        int count = values.length;
        if (count == 0) {
            current = null;
            return;
        }
        if (count == 1) {
            current = values[0];
            return;
        }
        // 값들은 같은 간격으로 놓여 있다.
        int last = count - 2;
        int index = (int) Math.floor(fraction * (count - 1));
        if (index < 0) {
            index = 0;
        } else if (index > last) {
            index = last;
        }
        float local = fraction * (count - 1) - index;
        Object from = values[index];
        Object to = values[index + 1];
        if (evaluator != null) {
            current = evaluator.evaluate(local, from, to);
        } else if (kind == 0) {
            float start = ((Number) from).floatValue();
            current = Float.valueOf(start + local * (((Number) to).floatValue() - start));
        } else if (kind == 1) {
            int start = ((Number) from).intValue();
            current = Integer.valueOf((int) (start + local * (((Number) to).intValue() - start)));
        } else {
            current = local < 1.0f ? from : to;
        }
    }
}
