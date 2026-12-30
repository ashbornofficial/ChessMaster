import 'dart:io' show File, Platform;
import 'package:flutter/material.dart';

enum AppThemePreset {
  graphite('Graphite', 'Matte charcoal & classic board green'),
  walnut('Walnut', 'Warm espresso & tournament brass'),
  slate('Slate', 'Cool steel gray & muted cobalt'),
  stone('Stone', 'Deep ash & warm terracotta');

  final String label;
  final String subtitle;
  const AppThemePreset(this.label, this.subtitle);
}

/// Semantic color tokens shared across ChessMaster's widgets and painters.
/// Designed around calm matte surfaces, 1px hairline borders, and high contrast.
@immutable
class ChessPalette extends ThemeExtension<ChessPalette> {
  final Color canvas;
  final Color canvasBottom;
  final Color surface;
  final Color surfaceElevated;
  final Color border;
  final Color accent;
  final Color accentSoft;
  final Color onAccent;
  final Color orbA;
  final Color orbB;
  final Color glassHighlight;
  final Color maia;
  final Color threat;
  final Color info;
  final Color boardLight;
  final Color boardDark;
  final Color lastMove;

  const ChessPalette({
    required this.canvas,
    required this.canvasBottom,
    required this.surface,
    required this.surfaceElevated,
    required this.border,
    required this.accent,
    required this.accentSoft,
    this.onAccent = const Color(0xff0f140f),
    this.orbA = Colors.transparent,
    this.orbB = Colors.transparent,
    this.glassHighlight = const Color(0xff2a2e37),
    required this.maia,
    required this.threat,
    required this.info,
    required this.boardLight,
    required this.boardDark,
    required this.lastMove,
  });

  static ChessPalette forPreset(AppThemePreset preset) => switch (preset) {
    AppThemePreset.graphite => const ChessPalette(
      canvas: Color(0xff121316),
      canvasBottom: Color(0xff121316),
      surface: Color(0xff181a1f),
      surfaceElevated: Color(0xff21242b),
      border: Color(0xff2c313b),
      accent: Color(0xff629f5e),
      accentSoft: Color(0xff1e2f1e),
      onAccent: Color(0xfff5f7f5),
      glassHighlight: Color(0xff2c313b),
      maia: Color(0xffd4a259),
      threat: Color(0xffd4615e),
      info: Color(0xff6c9ad4),
      boardLight: Color(0xffe4e6e0),
      boardDark: Color(0xff5f7c58),
      lastMove: Color(0x66c9d96f),
    ),
    AppThemePreset.walnut => const ChessPalette(
      canvas: Color(0xff141210),
      canvasBottom: Color(0xff141210),
      surface: Color(0xff1b1815),
      surfaceElevated: Color(0xff25201c),
      border: Color(0xff342d27),
      accent: Color(0xffc9a255),
      accentSoft: Color(0xff2d2515),
      onAccent: Color(0xff161209),
      glassHighlight: Color(0xff342d27),
      maia: Color(0xffd4874f),
      threat: Color(0xffcf5c57),
      info: Color(0xff7ba2c9),
      boardLight: Color(0xffe8d6b8),
      boardDark: Color(0xff9b7454),
      lastMove: Color(0x66d4c46a),
    ),
    AppThemePreset.slate => const ChessPalette(
      canvas: Color(0xff111419),
      canvasBottom: Color(0xff111419),
      surface: Color(0xff171b22),
      surfaceElevated: Color(0xff202630),
      border: Color(0xff2b3340),
      accent: Color(0xff5b8def),
      accentSoft: Color(0xff1b263d),
      onAccent: Color(0xfff4f7fc),
      glassHighlight: Color(0xff2b3340),
      maia: Color(0xffd4a259),
      threat: Color(0xffd4615e),
      info: Color(0xff7fa8e8),
      boardLight: Color(0xffdce2e8),
      boardDark: Color(0xff576b84),
      lastMove: Color(0x667aa6e0),
    ),
    AppThemePreset.stone => const ChessPalette(
      canvas: Color(0xff141414),
      canvasBottom: Color(0xff141414),
      surface: Color(0xff1b1b1c),
      surfaceElevated: Color(0xff242426),
      border: Color(0xff323236),
      accent: Color(0xffcc7a55),
      accentSoft: Color(0xff2d1f19),
      onAccent: Color(0xfffaf6f4),
      glassHighlight: Color(0xff323236),
      maia: Color(0xffd4a259),
      threat: Color(0xffd45d5d),
      info: Color(0xff7ea0c4),
      boardLight: Color(0xffe6e2db),
      boardDark: Color(0xff7d6f66),
      lastMove: Color(0x66d9b37a),
    ),
  };

  static ChessPalette of(BuildContext context) =>
      Theme.of(context).extension<ChessPalette>() ??
      forPreset(AppThemePreset.graphite);

  static File? _themeFile() {
    if (Platform.isAndroid || Platform.environment.containsKey('FLUTTER_TEST')) {
      return null;
    }
    final env = Platform.environment;
    if (Platform.isWindows) {
      final base = env['LOCALAPPDATA'];
      if (base == null || base.isEmpty) return null;
      return File('$base\\ChessMaster\\theme.txt');
    }
    final home = env['HOME'];
    if (home == null || home.isEmpty) return null;
    return File('$home/.config/chessmaster/theme.txt');
  }

  static AppThemePreset loadSavedPreset() {
    try {
      final file = _themeFile();
      if (file == null || !file.existsSync()) {
        return AppThemePreset.graphite;
      }
      final name = file.readAsStringSync().trim();
      for (final preset in AppThemePreset.values) {
        if (preset.name == name) return preset;
      }
    } catch (_) {}
    return AppThemePreset.graphite;
  }

  static void savePreset(AppThemePreset preset) {
    try {
      final file = _themeFile();
      if (file == null) return;
      file.parent.createSync(recursive: true);
      file.writeAsStringSync(preset.name);
    } catch (_) {}
  }

  @override
  ChessPalette copyWith({
    Color? canvas,
    Color? canvasBottom,
    Color? surface,
    Color? surfaceElevated,
    Color? border,
    Color? accent,
    Color? accentSoft,
    Color? onAccent,
    Color? orbA,
    Color? orbB,
    Color? glassHighlight,
    Color? maia,
    Color? threat,
    Color? info,
    Color? boardLight,
    Color? boardDark,
    Color? lastMove,
  }) => ChessPalette(
    canvas: canvas ?? this.canvas,
    canvasBottom: canvasBottom ?? this.canvasBottom,
    surface: surface ?? this.surface,
    surfaceElevated: surfaceElevated ?? this.surfaceElevated,
    border: border ?? this.border,
    accent: accent ?? this.accent,
    accentSoft: accentSoft ?? this.accentSoft,
    onAccent: onAccent ?? this.onAccent,
    orbA: orbA ?? this.orbA,
    orbB: orbB ?? this.orbB,
    glassHighlight: glassHighlight ?? this.glassHighlight,
    maia: maia ?? this.maia,
    threat: threat ?? this.threat,
    info: info ?? this.info,
    boardLight: boardLight ?? this.boardLight,
    boardDark: boardDark ?? this.boardDark,
    lastMove: lastMove ?? this.lastMove,
  );

  @override
  ChessPalette lerp(ThemeExtension<ChessPalette>? other, double t) {
    if (other is! ChessPalette) return this;
    return ChessPalette(
      canvas: Color.lerp(canvas, other.canvas, t)!,
      canvasBottom: Color.lerp(canvasBottom, other.canvasBottom, t)!,
      surface: Color.lerp(surface, other.surface, t)!,
      surfaceElevated: Color.lerp(surfaceElevated, other.surfaceElevated, t)!,
      border: Color.lerp(border, other.border, t)!,
      accent: Color.lerp(accent, other.accent, t)!,
      accentSoft: Color.lerp(accentSoft, other.accentSoft, t)!,
      onAccent: Color.lerp(onAccent, other.onAccent, t)!,
      orbA: Color.lerp(orbA, other.orbA, t)!,
      orbB: Color.lerp(orbB, other.orbB, t)!,
      glassHighlight: Color.lerp(glassHighlight, other.glassHighlight, t)!,
      maia: Color.lerp(maia, other.maia, t)!,
      threat: Color.lerp(threat, other.threat, t)!,
      info: Color.lerp(info, other.info, t)!,
      boardLight: Color.lerp(boardLight, other.boardLight, t)!,
      boardDark: Color.lerp(boardDark, other.boardDark, t)!,
      lastMove: Color.lerp(lastMove, other.lastMove, t)!,
    );
  }
}

ThemeData buildChessPilotTheme([
  AppThemePreset preset = AppThemePreset.graphite,
]) {
  final p = ChessPalette.forPreset(preset);
  final scheme = ColorScheme.fromSeed(
    seedColor: p.accent,
    brightness: Brightness.dark,
    primary: p.accent,
    onPrimary: p.onAccent,
    surface: p.surface,
    error: p.threat,
  );
  return ThemeData(
    useMaterial3: true,
    brightness: Brightness.dark,
    scaffoldBackgroundColor: p.canvas,
    colorScheme: scheme,
    extensions: [p],
    cardTheme: CardThemeData(
      color: p.surface,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: p.border, width: 1),
      ),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: p.surface,
      surfaceTintColor: Colors.transparent,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(color: p.border, width: 1),
      ),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        backgroundColor: p.accent,
        foregroundColor: p.onAccent,
        disabledBackgroundColor: p.surfaceElevated,
        disabledForegroundColor: Colors.white38,
        elevation: 0,
        minimumSize: const Size(0, 42),
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        textStyle: const TextStyle(
          fontSize: 13.5,
          fontWeight: FontWeight.w600,
          letterSpacing: 0.1,
        ),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        foregroundColor: const Color(0xffeaecef),
        side: BorderSide(color: p.border),
        backgroundColor: p.surfaceElevated,
        minimumSize: const Size(0, 36),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
      ),
    ),
    segmentedButtonTheme: SegmentedButtonThemeData(
      style: ButtonStyle(
        shape: WidgetStatePropertyAll(
          RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        ),
        side: WidgetStatePropertyAll(BorderSide(color: p.border)),
        backgroundColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return p.accentSoft;
          return p.surfaceElevated;
        }),
        foregroundColor: WidgetStateProperty.resolveWith((states) {
          if (states.contains(WidgetState.selected)) return p.accent;
          return Colors.white70;
        }),
        textStyle: const WidgetStatePropertyAll(
          TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600),
        ),
      ),
    ),
    checkboxTheme: CheckboxThemeData(
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4)),
      side: BorderSide(color: p.border, width: 1.4),
      fillColor: WidgetStateProperty.resolveWith((states) {
        if (states.contains(WidgetState.selected)) return p.accent;
        return Colors.transparent;
      }),
      checkColor: WidgetStatePropertyAll(p.onAccent),
    ),
    sliderTheme: SliderThemeData(
      trackHeight: 4,
      trackGap: 0,
      activeTrackColor: p.accent,
      inactiveTrackColor: p.surfaceElevated,
      thumbColor: const Color(0xfff2efe9),
      overlayColor: p.accent.withValues(alpha: 0.14),
      tickMarkShape: SliderTickMarkShape.noTickMark,
      thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 7),
      overlayShape: const RoundSliderOverlayShape(overlayRadius: 14),
    ),
    dividerTheme: DividerThemeData(color: p.border, thickness: 1, space: 20),
    chipTheme: ChipThemeData(
      backgroundColor: p.surfaceElevated,
      side: BorderSide(color: p.border),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
      labelStyle: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
    ),
    tooltipTheme: TooltipThemeData(
      decoration: BoxDecoration(
        color: p.surfaceElevated,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: p.border),
      ),
      textStyle: const TextStyle(fontSize: 11.5, color: Color(0xffeaecef)),
    ),
  );
}
