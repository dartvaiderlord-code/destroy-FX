package org.destroyfx.nativeapp;

import android.app.NativeActivity;
import android.content.Intent;
import android.net.Uri;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

// OS-only bridge to Android's Storage Access Framework. All editor UI,
// simulation, project handling and rendering run in the Rust native library.
public final class MainActivity extends NativeActivity {
    static { System.loadLibrary("destroy_fx"); }
    private static native void nativeLoaded(int kind, byte[] bytes);
    private static native void nativeStatus(String message);
    private int openKind = -1;
    private byte[] pendingSave;
    private boolean dialogOpen;
    public void pickFile(int kind) {
        runOnUiThread(() -> {
            if (dialogOpen) return;
            openKind = kind;
            Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE);
            i.setType(kind == -2 || kind == -3 ? "application/json" : "image/*");
            if (kind == -2 || kind == -3) i.setType("*/*");
            try { dialogOpen = true; startActivityForResult(i, 101); }
            catch (Exception e) { dialogOpen = false; nativeStatus("Не удалось открыть выбор файла"); }
        });
    }
    public void saveFile(String name, String mime, byte[] bytes) {
        runOnUiThread(() -> {
            if (dialogOpen) { nativeStatus("Сначала закройте текущий диалог"); return; }
            pendingSave = bytes;
            Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE);
            i.setType(mime);
            i.putExtra(Intent.EXTRA_TITLE, name);
            try { dialogOpen = true; startActivityForResult(i, 102); }
            catch (Exception e) { dialogOpen = false; pendingSave = null; nativeStatus("Не удалось открыть сохранение"); }
        });
    }
    @Override protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != 101 && requestCode != 102) return;
        dialogOpen = false;
        if (resultCode != RESULT_OK || data == null || data.getData() == null) {
            pendingSave = null; nativeStatus("Операция отменена"); return;
        }
        final Uri uri = data.getData();
        if (requestCode == 101) {
            final int kind = openKind;
            new Thread(() -> {
                try (InputStream in = getContentResolver().openInputStream(uri);
                     ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                    if (in == null) throw new Exception("No input");
                    byte[] buf = new byte[65536]; int n;
                    while ((n = in.read(buf)) != -1) {
                        if (out.size() + n > 24_000_000) throw new Exception("File too large");
                        out.write(buf, 0, n);
                    }
                    nativeLoaded(kind, out.toByteArray());
                } catch (Exception e) { nativeStatus("Ошибка чтения файла: " + e.getMessage()); }
            }, "destroy-import").start();
        } else {
            final byte[] bytes = pendingSave; pendingSave = null;
            if (bytes == null) { nativeStatus("Нет данных для сохранения"); return; }
            new Thread(() -> {
                try (OutputStream out = getContentResolver().openOutputStream(uri, "wt")) {
                    if (out == null) throw new Exception("No output");
                    out.write(bytes); out.flush(); nativeStatus("Файл сохранён");
                } catch (Exception e) { nativeStatus("Ошибка записи: " + e.getMessage()); }
            }, "destroy-export").start();
        }
    }
}
