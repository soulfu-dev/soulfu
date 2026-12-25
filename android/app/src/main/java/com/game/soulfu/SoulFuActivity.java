package com.game.soulfu;

import android.content.pm.PackageManager;
import android.os.Bundle;
import android.util.Log;

import org.libsdl.app.SDLActivity;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

public class SoulFuActivity extends SDLActivity {
    private static final String TAG = "SoulFu";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // The game reads datafile.sdf from the internal storage (it chdirs there), so
        // copy it out of the APK before SDL starts the native code.
        extractAsset("datafile.sdf");
        super.onCreate(savedInstanceState);
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        // The game keeps its state in globals; start fresh next time.
        System.exit(0);
    }

    @Override
    protected String[] getLibraries() {
        return new String[] { "soulfu" };
    }

    // Copies an asset to the internal storage when it is missing or the app was
    // installed or updated after the copy was made, so an update brings new data.
    private void extractAsset(String filename) {
        File outFile = new File(getFilesDir(), filename);
        long installed = 0;
        try {
            installed = getPackageManager().getPackageInfo(getPackageName(), 0).lastUpdateTime;
        } catch (PackageManager.NameNotFoundException e) {
            Log.w(TAG, "Could not read the install time", e);
        }
        if (outFile.exists() && outFile.lastModified() >= installed) {
            return;
        }

        // Write to a temporary file first, so an interrupted copy never leaves a
        // truncated datafile behind.
        File tmpFile = new File(getFilesDir(), filename + ".tmp");
        try (InputStream in = getAssets().open(filename);
             OutputStream out = new FileOutputStream(tmpFile)) {
            byte[] buffer = new byte[64 * 1024];
            int read;
            while ((read = in.read(buffer)) != -1) {
                out.write(buffer, 0, read);
            }
        } catch (Exception e) {
            Log.e(TAG, "Failed to extract " + filename, e);
            tmpFile.delete();
            return;
        }
        if (!tmpFile.renameTo(outFile)) {
            Log.e(TAG, "Failed to replace " + filename);
            tmpFile.delete();
            return;
        }
        Log.i(TAG, "Extracted " + filename);
    }
}
