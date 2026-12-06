# Android Home Screen Widget Setup

After initializing the Android project via `npm run android:init` (`tauri android init`), copy the ready-made native AppWidget templates into `src-tauri/gen/android/app/src/main/`:

1. Copy `android-widget/AgentMeterWidgetProvider.kt` → `src-tauri/gen/android/app/src/main/java/dev/agentmeter/app/widget/AgentMeterWidgetProvider.kt`
2. Copy `android-widget/res/layout/widget_agentmeter.xml` → `src-tauri/gen/android/app/src/main/res/layout/widget_agentmeter.xml`
3. Copy `android-widget/res/xml/agentmeter_widget_info.xml` → `src-tauri/gen/android/app/src/main/res/xml/agentmeter_widget_info.xml`
4. Register the `<receiver>` inside `src-tauri/gen/android/app/src/main/AndroidManifest.xml` under `<application>`:

```xml
<receiver
    android:name=".widget.AgentMeterWidgetProvider"
    android:exported="true">
    <intent-filter>
        <action android:name="android.appwidget.action.APPWIDGET_UPDATE" />
    </intent-filter>
    <meta-data
        android:name="android.appwidget.provider"
        android:resource="@xml/agentmeter_widget_info" />
</receiver>
```

5. Build APK via `npm run android:build`.
