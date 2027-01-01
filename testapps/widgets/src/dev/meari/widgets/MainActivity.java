package dev.meari.widgets;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.pm.PackageManager;
import android.content.res.TypedArray;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.drawable.Drawable;
import android.os.AsyncTask;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.CompoundButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.ProgressBar;
import android.widget.RadioGroup;
import android.widget.SeekBar;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.ToggleButton;
import java.util.ArrayList;

/**
 * 여러 가지 부품을 한 화면에 모은 테스트 앱: 목록, 켜고 끄는 단추들, 막대, 고르는 상자,
 * 그림, 도형 바탕, 스타일, 옵션 메뉴, 클립보드, 뒤에서 하는 일(AsyncTask).
 * 무슨 일이 일어났는지는 맨 위의 글자(status)에 적는다.
 */
public class MainActivity extends Activity {
    private TextView status;
    private final ArrayList<String> fruits = new ArrayList<String>();
    private ArrayAdapter<String> adapter;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        setContentView(R.layout.main);
        status = (TextView) findViewById(R.id.status);
        status.setText(WidgetsApp.greeting);

        CheckBox check = (CheckBox) findViewById(R.id.check);
        check.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
            public void onCheckedChanged(CompoundButton button, boolean checked) {
                status.setText(checked ? "알림: 켜짐" : "알림: 꺼짐");
            }
        });

        final ToggleButton toggle = (ToggleButton) findViewById(R.id.toggle);
        toggle.setOnClickListener(new View.OnClickListener() {
            public void onClick(View view) {
                status.setText("상태: " + toggle.getText());
            }
        });

        RadioGroup group = (RadioGroup) findViewById(R.id.group);
        group.setOnCheckedChangeListener(new RadioGroup.OnCheckedChangeListener() {
            public void onCheckedChanged(RadioGroup radios, int id) {
                status.setText(id == R.id.large ? "크기: 크게" : "크기: 작게");
            }
        });

        final ProgressBar progress = (ProgressBar) findViewById(R.id.progress);
        SeekBar seek = (SeekBar) findViewById(R.id.seek);
        seek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            public void onProgressChanged(SeekBar bar, int value, boolean fromUser) {
                progress.setProgress(value);
                status.setText("값: " + value + (fromUser ? " (손으로)" : ""));
            }

            public void onStartTrackingTouch(SeekBar bar) {
            }

            public void onStopTrackingTouch(SeekBar bar) {
            }
        });

        Spinner spinner = (Spinner) findViewById(R.id.spinner);
        spinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            private boolean first = true;

            public void onItemSelected(AdapterView<?> parent, View view, int position, long id) {
                // 폰에서처럼 처음 한 번은 사용자가 고르지 않아도 불린다.
                if (first) {
                    first = false;
                    return;
                }
                status.setText("색: " + parent.getItemAtPosition(position));
            }

            public void onNothingSelected(AdapterView<?> parent) {
            }
        });

        fruits.add("사과");
        fruits.add("배");
        fruits.add("감");
        adapter = new ArrayAdapter<String>(this, android.R.layout.simple_list_item_1, fruits);
        ListView list = (ListView) findViewById(R.id.list);
        list.setAdapter(adapter);
        list.setOnItemClickListener(new AdapterView.OnItemClickListener() {
            public void onItemClick(AdapterView<?> parent, View view, int position, long id) {
                status.setText(getString(R.string.count, adapter.getCount(),
                        adapter.getItem(position)));
            }
        });

        list.setOnItemLongClickListener(new AdapterView.OnItemLongClickListener() {
            public boolean onItemLongClick(AdapterView<?> parent, View view, int position,
                    long id) {
                status.setText("길게: " + adapter.getItem(position));
                return true;
            }
        });

        findViewById(R.id.sum).setOnClickListener(new View.OnClickListener() {
            public void onClick(View view) {
                new Sum().execute(100);
            }
        });

        final LinearLayout rows = (LinearLayout) findViewById(R.id.rows);
        findViewById(R.id.add_row).setOnClickListener(new View.OnClickListener() {
            public void onClick(View view) {
                View row = getLayoutInflater().inflate(R.layout.row, rows, false);
                row.setTag("줄 " + (rows.getChildCount() + 1));
                ((TextView) row).setText((String) row.getTag());
                rows.addView(row);
                fruits.add("귤");
                adapter.notifyDataSetChanged();
            }
        });

        // 코드로 크기를 바꾼다: 단추가 부모에게 바라는 너비를 고쳐 다시 준다.
        findViewById(R.id.grow).setOnClickListener(new View.OnClickListener() {
            public void onClick(View view) {
                ViewGroup.LayoutParams params = view.getLayoutParams();
                params.width = 200;
                view.setLayoutParams(params);
                status.setText("너비: " + params.width);
            }
        });
    }

    /** 화면 XML의 onClick. 리소스에서 값들을 꺼내 본다. */
    public void onBadge(View view) {
        ImageView image = (ImageView) findViewById(R.id.image);
        Drawable dot = image.getDrawable();
        Bitmap bitmap = BitmapFactory.decodeResource(getResources(), R.drawable.dot);
        TypedArray steps = getResources().obtainTypedArray(R.array.steps);
        int last = steps.getInt(2, -1);
        steps.recycle();
        String version = "?";
        try {
            version = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
        } catch (PackageManager.NameNotFoundException e) {
            version = "없음";
        }
        status.setText("그림 " + dot.getIntrinsicWidth() + "x" + bitmap.getHeight()
                + " 점 " + Integer.toHexString(bitmap.getPixel(16, 4))
                + " 단계 " + last
                + " 여백 " + getResources().getDimensionPixelSize(R.dimen.row_pad)
                + " 판 " + version);
        view.setBackgroundResource(R.drawable.pressable);
    }

    @Override
    public boolean onCreateOptionsMenu(Menu menu) {
        getMenuInflater().inflate(R.menu.main, menu);
        menu.add(0, 99, 0, "지우기");
        return true;
    }

    @Override
    public boolean onOptionsItemSelected(MenuItem item) {
        ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        switch (item.getItemId()) {
            case R.id.menu_copy:
                clipboard.setPrimaryClip(ClipData.newPlainText("상태", status.getText()));
                status.setText("복사함");
                return true;
            case R.id.menu_paste:
                ClipData clip = clipboard.getPrimaryClip();
                status.setText(clip == null ? "붙일 것 없음"
                        : "붙임: " + clip.getItemAt(0).getText());
                return true;
            case R.id.menu_about:
                status.setText("이 앱은 부품 검사용");
                return true;
            case 99:
                status.setText("");
                return true;
            default:
                return super.onOptionsItemSelected(item);
        }
    }

    /** 다른 스레드에서 1부터 n까지 더하고, 결과를 화면 스레드에서 보여 준다. */
    private class Sum extends AsyncTask<Integer, Integer, Long> {
        @Override
        protected void onPreExecute() {
            status.setText("계산 중");
        }

        @Override
        protected Long doInBackground(Integer... limits) {
            long total = 0;
            for (int i = 1; i <= limits[0]; i++) {
                total += i;
            }
            return total;
        }

        @Override
        protected void onPostExecute(Long total) {
            status.setText("합: " + total);
        }
    }
}
