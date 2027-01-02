package dev.meari.label;

import android.app.Activity;
import android.content.res.Resources;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 리소스 테스트 앱: 글자·색·숫자를 코드에 적지 않고 리소스 번호로 꺼내 보여 준다.
 * 앱 이름도 리소스(@string/app_name)다.
 */
public class LabelActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        final Resources res = getResources();

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        TextView greeting = new TextView(this);
        greeting.setText(getString(R.string.greeting));
        root.addView(greeting);

        TextView alias = new TextView(this);
        alias.setText(res.getText(R.string.alias));
        root.addView(alias);

        final TextView detail = new TextView(this);
        detail.setText(res.getInteger(R.integer.answer) + " " + res.getBoolean(R.bool.yes));
        root.addView(detail);

        Button button = new Button(this);
        button.setText(getString(R.string.button));
        button.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                String text = Integer.toHexString(res.getColor(R.color.sky))
                        + " " + Integer.toHexString(res.getColor(R.color.moon));
                try {
                    // 없는 번호는 예외가 되어야 한다. (글자가 아닌 리소스는 폰에서처럼 글자로
                    // 바뀌어 나오므로 아래의 "글자아님"은 붙지 않는다.)
                    res.getString(0x7f990000);
                } catch (Resources.NotFoundException e) {
                    text += " 없음";
                }
                try {
                    res.getString(R.color.sky);
                } catch (Resources.NotFoundException e) {
                    text += " 글자아님";
                }
                detail.setText(text);
            }
        });
        root.addView(button);

        setContentView(root);
    }
}
