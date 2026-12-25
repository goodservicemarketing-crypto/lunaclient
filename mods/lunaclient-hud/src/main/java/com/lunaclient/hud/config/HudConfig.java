package com.lunaclient.hud.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;

public class HudConfig {
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
    private static final Path CONFIG_PATH =
            FabricLoader.getInstance().getConfigDir().resolve("lunaclient-hud.json");

    public static class ModuleState {
        public boolean enabled;
        public int x;
        public int y;
        public float opacity = 0.72f;
        public int textColor = 0xF6F4FC;

        public ModuleState(boolean enabled, int x, int y) {
            this.enabled = enabled;
            this.x = x;
            this.y = y;
        }
    }

    public boolean customMainMenuEnabled = true;
    public boolean toggleSprintEnabled = true;
    public boolean toggleSneakEnabled = false;
    public int accentColor = 0x9A69FF;
    public Map<String, ModuleState> modules = new LinkedHashMap<>();

    public static HudConfig createDefault() {
        HudConfig cfg = new HudConfig();
        cfg.modules.put("fps", new ModuleState(true, 10, 10));
        cfg.modules.put("cps", new ModuleState(true, 10, 30));
        cfg.modules.put("keystrokes", new ModuleState(true, 10, 56));
        cfg.modules.put("coordinates", new ModuleState(true, 10, 128));
        cfg.modules.put("direction", new ModuleState(true, 10, 168));
        cfg.modules.put("ping", new ModuleState(true, 10, 188));
        cfg.modules.put("sprint", new ModuleState(true, 10, 208));
        cfg.modules.put("combo", new ModuleState(false, 10, 228));
        cfg.modules.put("stopwatch", new ModuleState(false, 10, 248));
        cfg.modules.put("armor", new ModuleState(true, 260, 10));
        cfg.modules.put("potions", new ModuleState(false, 260, 60));
        return cfg;
    }

    public static HudConfig load() {
        if (Files.exists(CONFIG_PATH)) {
            try {
                String raw = Files.readString(CONFIG_PATH);
                HudConfig loaded = GSON.fromJson(raw, HudConfig.class);
                if (loaded != null && loaded.modules != null && !loaded.modules.isEmpty()) {
                    return loaded;
                }
            } catch (IOException ignored) {
            }
        }
        HudConfig def = createDefault();
        def.save();
        return def;
    }

    public void save() {
        try {
            Files.createDirectories(CONFIG_PATH.getParent());
            Files.writeString(CONFIG_PATH, GSON.toJson(this));
        } catch (IOException ignored) {
        }
    }
}
