/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.graphics.drawable.Drawable;
import android.view.ContextMenu;
import android.view.Menu;
import android.view.MenuItem;
import android.view.SubMenu;
import android.view.View;
import java.util.ArrayList;

/**
 * 메뉴와 그 항목의 구현. 메뉴는 항목들을 목록으로 늘어놓은 대화 상자로 보여 준다
 * (메뉴 키나 F10으로 연다).
 */
public class MenuImpl implements SubMenu, ContextMenu {
    private final Context context;
    private final ArrayList<Item> items = new ArrayList<Item>();
    /** 딸린 메뉴이면 그 주인 항목. */
    private final Item owner;
    private CharSequence header;

    public MenuImpl(Context context) {
        this(context, null);
    }

    private MenuImpl(Context context, Item owner) {
        this.context = context;
        this.owner = owner;
    }

    /** 화면의 메뉴를 (처음이면 만들고) 대화 상자로 보여 준다. */
    public static void open(Activity activity) {
        MenuImpl menu = (MenuImpl) Host.activityMenu(activity);
        if (menu == null) {
            menu = new MenuImpl(activity);
            // 화면이 먼저 채우고, 그 화면에 붙은 조각들이 더한다.
            boolean any = activity.onCreateOptionsMenu(menu);
            any |= android.app.FragmentManagerImpl.createMenu(activity, menu);
            if (!any) {
                return;
            }
            Host.setActivityMenu(activity, menu);
        }
        if (activity.onPrepareOptionsMenu(menu)) {
            android.app.FragmentManagerImpl.prepareMenu(activity, menu);
            menu.show(activity);
        }
    }

    /** 화면이 메뉴를 다시 만들게 한다 (invalidateOptionsMenu). */
    public static void forget(Activity activity) {
        Host.setActivityMenu(activity, null);
    }

    private void show(final Activity activity) {
        final ArrayList<Item> shown = new ArrayList<Item>();
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).visible) {
                shown.add(items.get(i));
            }
        }
        if (shown.isEmpty()) {
            return;
        }
        CharSequence[] names = new CharSequence[shown.size()];
        for (int i = 0; i < names.length; i++) {
            Item item = shown.get(i);
            String mark = item.checkable ? (item.checked ? "✓ " : "   ") : "";
            names[i] = mark + item.title;
        }
        AlertDialog.Builder builder = new AlertDialog.Builder(activity);
        if (header != null) {
            builder.setTitle(header);
        }
        builder.setItems(names, new DialogInterface.OnClickListener() {
            public void onClick(DialogInterface dialog, int which) {
                shown.get(which).pick(activity);
            }
        });
        builder.show();
    }

    /** 화면의 메뉴가 아닌 곳(PopupMenu)에서 항목이 골렸을 때 받는 것. */
    public interface Picker {
        boolean picked(MenuItem item);
    }

    /**
     * 이 메뉴를 대화 상자로 보여 주고, 고른 항목을 picker에 알린다 (딸린 메뉴는 이어서 연다).
     * 닫히면 (골랐든 아니든) dismissed를 부른다.
     */
    public void showPopup(final Context context, final Picker picker, final Runnable dismissed) {
        final ArrayList<Item> shown = new ArrayList<Item>();
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).visible) {
                shown.add(items.get(i));
            }
        }
        if (shown.isEmpty()) {
            if (dismissed != null) {
                dismissed.run();
            }
            return;
        }
        CharSequence[] names = new CharSequence[shown.size()];
        for (int i = 0; i < names.length; i++) {
            Item item = shown.get(i);
            String mark = item.checkable ? (item.checked ? "✓ " : "   ") : "";
            names[i] = mark + item.title;
        }
        final boolean[] chained = new boolean[1];
        AlertDialog.Builder builder = new AlertDialog.Builder(context);
        if (header != null) {
            builder.setTitle(header);
        }
        builder.setItems(names, new DialogInterface.OnClickListener() {
            public void onClick(DialogInterface dialog, int which) {
                Item item = shown.get(which);
                if (!item.enabled) {
                    return;
                }
                if (item.subMenu != null) {
                    chained[0] = true;
                    item.subMenu.showPopup(context, picker, dismissed);
                    return;
                }
                if (item.listener != null && item.listener.onMenuItemClick(item)) {
                    return;
                }
                if (picker != null) {
                    picker.picked(item);
                }
            }
        });
        builder.setOnDismissListener(new DialogInterface.OnDismissListener() {
            public void onDismiss(DialogInterface dialog) {
                if (!chained[0] && dismissed != null) {
                    dismissed.run();
                }
            }
        });
        builder.show();
    }

    private Item insert(int group, int id, int order, CharSequence title) {
        Item item = new Item(group, id, order, title);
        int at = items.size();
        while (at > 0 && items.get(at - 1).order > order) {
            at--;
        }
        items.add(at, item);
        return item;
    }

    public MenuItem add(CharSequence title) {
        return insert(0, 0, 0, title);
    }

    public MenuItem add(int titleRes) {
        return insert(0, 0, 0, context.getString(titleRes));
    }

    public MenuItem add(int groupId, int itemId, int order, CharSequence title) {
        return insert(groupId, itemId, order, title);
    }

    public MenuItem add(int groupId, int itemId, int order, int titleRes) {
        return insert(groupId, itemId, order, context.getString(titleRes));
    }

    public SubMenu addSubMenu(CharSequence title) {
        return addSubMenu(0, 0, 0, title);
    }

    public SubMenu addSubMenu(int titleRes) {
        return addSubMenu(0, 0, 0, context.getString(titleRes));
    }

    public SubMenu addSubMenu(int groupId, int itemId, int order, CharSequence title) {
        Item item = insert(groupId, itemId, order, title);
        item.subMenu = new MenuImpl(context, item);
        item.subMenu.header = title;
        return item.subMenu;
    }

    public SubMenu addSubMenu(int groupId, int itemId, int order, int titleRes) {
        return addSubMenu(groupId, itemId, order, context.getString(titleRes));
    }

    public void removeItem(int id) {
        for (int i = items.size() - 1; i >= 0; i--) {
            if (items.get(i).id == id) {
                items.remove(i);
            }
        }
    }

    public void removeGroup(int groupId) {
        for (int i = items.size() - 1; i >= 0; i--) {
            if (items.get(i).group == groupId) {
                items.remove(i);
            }
        }
    }

    public void clear() {
        items.clear();
    }

    public void setGroupCheckable(int group, boolean checkable, boolean exclusive) {
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).group == group) {
                items.get(i).checkable = checkable;
                items.get(i).exclusive = exclusive;
            }
        }
    }

    public void setGroupVisible(int group, boolean visible) {
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).group == group) {
                items.get(i).visible = visible;
            }
        }
    }

    public void setGroupEnabled(int group, boolean enabled) {
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).group == group) {
                items.get(i).enabled = enabled;
            }
        }
    }

    public boolean hasVisibleItems() {
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i).visible) {
                return true;
            }
        }
        return false;
    }

    public MenuItem findItem(int id) {
        for (int i = 0; i < items.size(); i++) {
            Item item = items.get(i);
            if (item.id == id) {
                return item;
            }
            if (item.subMenu != null) {
                MenuItem inside = item.subMenu.findItem(id);
                if (inside != null) {
                    return inside;
                }
            }
        }
        return null;
    }

    public int size() {
        return items.size();
    }

    public MenuItem getItem(int index) {
        return items.get(index);
    }

    public void close() {
    }

    public boolean performIdentifierAction(int id, int flags) {
        MenuItem item = findItem(id);
        if (item instanceof Item && context instanceof Activity) {
            ((Item) item).pick((Activity) context);
            return true;
        }
        return false;
    }

    public void setQwertyMode(boolean isQwerty) {
    }

    public MenuImpl setHeaderTitle(int titleRes) {
        header = context.getString(titleRes);
        return this;
    }

    public MenuImpl setHeaderTitle(CharSequence title) {
        header = title;
        return this;
    }

    public MenuImpl setHeaderIcon(int iconRes) {
        return this;
    }

    public MenuImpl setHeaderIcon(Drawable icon) {
        return this;
    }

    public MenuImpl setHeaderView(View view) {
        return this;
    }

    public void clearHeader() {
        header = null;
    }

    public SubMenu setIcon(int iconRes) {
        return this;
    }

    public SubMenu setIcon(Drawable icon) {
        return this;
    }

    public MenuItem getItem() {
        return owner;
    }

    /** 메뉴의 항목. */
    private final class Item implements MenuItem {
        final int group;
        final int id;
        final int order;
        CharSequence title;
        CharSequence condensed;
        Drawable icon;
        Intent intent;
        boolean checkable;
        boolean exclusive;
        boolean checked;
        boolean visible = true;
        boolean enabled = true;
        MenuImpl subMenu;
        OnMenuItemClickListener listener;
        char numeric;
        char alphabetic;
        View actionView;

        Item(int group, int id, int order, CharSequence title) {
            this.group = group;
            this.id = id;
            this.order = order;
            this.title = title;
        }

        /** 사용자가 이 항목을 골랐다. */
        void pick(Activity activity) {
            if (!enabled) {
                return;
            }
            if (subMenu != null) {
                subMenu.show(activity);
                return;
            }
            if (listener != null && listener.onMenuItemClick(this)) {
                return;
            }
            if (activity.onOptionsItemSelected(this)) {
                return;
            }
            if (android.app.FragmentManagerImpl.menuItem(activity, this)) {
                return;
            }
            if (intent != null) {
                activity.startActivity(intent);
            }
        }

        public int getItemId() {
            return id;
        }

        public int getGroupId() {
            return group;
        }

        public int getOrder() {
            return order;
        }

        public MenuItem setTitle(CharSequence title) {
            this.title = title;
            return this;
        }

        public MenuItem setTitle(int title) {
            this.title = context.getString(title);
            return this;
        }

        public CharSequence getTitle() {
            return title;
        }

        public MenuItem setTitleCondensed(CharSequence title) {
            condensed = title;
            return this;
        }

        public CharSequence getTitleCondensed() {
            return condensed != null ? condensed : title;
        }

        public MenuItem setIcon(Drawable icon) {
            this.icon = icon;
            return this;
        }

        public MenuItem setIcon(int iconRes) {
            return this;
        }

        public Drawable getIcon() {
            return icon;
        }

        public MenuItem setIntent(Intent intent) {
            this.intent = intent;
            return this;
        }

        public Intent getIntent() {
            return intent;
        }

        public MenuItem setShortcut(char numericChar, char alphaChar) {
            numeric = numericChar;
            alphabetic = alphaChar;
            return this;
        }

        public MenuItem setNumericShortcut(char numericChar) {
            numeric = numericChar;
            return this;
        }

        public char getNumericShortcut() {
            return numeric;
        }

        public MenuItem setAlphabeticShortcut(char alphaChar) {
            alphabetic = alphaChar;
            return this;
        }

        public char getAlphabeticShortcut() {
            return alphabetic;
        }

        public MenuItem setCheckable(boolean checkable) {
            this.checkable = checkable;
            return this;
        }

        public boolean isCheckable() {
            return checkable;
        }

        public MenuItem setChecked(boolean checked) {
            // 하나만 고르는 묶음이면 같은 묶음의 다른 항목은 꺼진다.
            if (exclusive && checked) {
                for (int i = 0; i < items.size(); i++) {
                    if (items.get(i).group == group) {
                        items.get(i).checked = false;
                    }
                }
            }
            this.checked = checked;
            return this;
        }

        public boolean isChecked() {
            return checked;
        }

        public MenuItem setVisible(boolean visible) {
            this.visible = visible;
            return this;
        }

        public boolean isVisible() {
            return visible;
        }

        public MenuItem setEnabled(boolean enabled) {
            this.enabled = enabled;
            return this;
        }

        public boolean isEnabled() {
            return enabled;
        }

        public boolean hasSubMenu() {
            return subMenu != null;
        }

        public SubMenu getSubMenu() {
            return subMenu;
        }

        public MenuItem setOnMenuItemClickListener(OnMenuItemClickListener listener) {
            this.listener = listener;
            return this;
        }

        public ContextMenu.ContextMenuInfo getMenuInfo() {
            return null;
        }

        public void setShowAsAction(int actionEnum) {
        }

        public MenuItem setShowAsActionFlags(int actionEnum) {
            return this;
        }

        public MenuItem setActionView(View view) {
            actionView = view;
            return this;
        }

        public MenuItem setActionView(int resId) {
            return this;
        }

        public View getActionView() {
            return actionView;
        }

        public boolean expandActionView() {
            return false;
        }

        public boolean collapseActionView() {
            return false;
        }

        public boolean isActionViewExpanded() {
            return false;
        }

        public MenuItem setOnActionExpandListener(OnActionExpandListener listener) {
            return this;
        }
    }
}
