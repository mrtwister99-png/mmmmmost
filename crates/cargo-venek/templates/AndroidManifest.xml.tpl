<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">

    <application
        android:label="{{label}}"
        android:theme="@android:style/Theme.DeviceDefault">

        <meta-data android:name="venek.library" android:value="venek_{{name}}" />

        <activity android:name="cz.venek.VenekActivity" android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
