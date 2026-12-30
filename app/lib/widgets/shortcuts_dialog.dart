import 'dart:io' show Platform;
import 'package:flutter/material.dart';
import '../diagnostics.dart';
import '../pilot_controller.dart';
import 'studio_components.dart';
import 'theme.dart';

class ShortcutsDialog extends StatelessWidget {
  final PilotController controller;
  const ShortcutsDialog({super.key, required this.controller});

  Widget _row(String keys, String desc) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 3.5),
    child: Row(
      children: [
        Expanded(
          child: Text(
            desc,
            style: const TextStyle(fontSize: 12, color: Colors.white70),
          ),
        ),
        const SizedBox(width: 8),
        KbdBadge(keys),
      ],
    ),
  );

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return AlertDialog(
      title: Row(
        children: [
          Icon(
            controller.isAndroid ? Icons.help_outline : Icons.keyboard_rounded,
            color: p.accent,
            size: 20,
          ),
          const SizedBox(width: 8),
          Expanded(
            child: Text(
              controller.isAndroid ? 'Phone controls' : 'Keyboard shortcuts',
            ),
          ),
        ],
      ),
      scrollable: true,
      content: controller.isAndroid
          ? const Text(
              'Choose your color (Auto finds it from the board), enable touch control, then share your entire display.\n\nSwitch to the board and tap the floating bubble for Play, Auto and Stop. The small W / B / Auto button in the panel switches your color between moves. Drag the bubble or panel header to move it away from the board.\n\nStart Play or Auto on your turn. Tap Stop to pause; opening this dashboard also pauses moves.',
              style: TextStyle(fontSize: 12.5, color: Colors.white70),
            )
          : SizedBox(
              width: 310,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                mainAxisSize: MainAxisSize.min,
                children: [
                  const SectionLabel(
                    icon: Icons.palette_outlined,
                    text: 'Color screen',
                  ),
                  const SizedBox(height: 4),
                  _row('F', 'Find color from board (Auto)'),
                  _row('W / B', 'Play as White / Black'),
                  _row('D / C', 'Drag / Click move mode'),
                  _row('↑ / ↓', 'Screenshot delay'),
                  const Divider(height: 16),
                  const SectionLabel(
                    icon: Icons.play_circle_outline,
                    text: 'While playing',
                  ),
                  const SizedBox(height: 4),
                  _row('P', 'Play next move'),
                  _row('A', 'Auto play on / off'),
                  _row('H', 'Coach hint arrows on / off'),
                  _row('K / Q', 'Kingside / queenside castling'),
                  _row('← / →', 'Depth (Stockfish) / Rating (Maia)'),
                  _row('Esc', 'Stop & return to picker'),
                  const Divider(height: 16),
                  SectionLabel(
                    icon: Icons.public_rounded,
                    text: 'Global (any window)',
                    color: p.accent,
                  ),
                  const SizedBox(height: 4),
                  _row(
                    Platform.isMacOS ? '⌥⇧P' : 'Alt+Shift+P',
                    'Play next move',
                  ),
                  _row(
                    Platform.isMacOS ? '⌥⇧A' : 'Alt+Shift+A',
                    'Auto play on / off',
                  ),
                  _row(Platform.isMacOS ? '⌥⇧S' : 'Alt+Shift+S', 'Stop'),
                  if (controller.hotkeyProblem != null) ...[
                    const SizedBox(height: 10),
                    Container(
                      padding: const EdgeInsets.all(8),
                      decoration: BoxDecoration(
                        color: p.maia.withValues(alpha: 0.12),
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(
                          color: p.maia.withValues(alpha: 0.35),
                        ),
                      ),
                      child: Text(
                        controller.hotkeyProblem!,
                        style: TextStyle(fontSize: 11, color: p.maia),
                      ),
                    ),
                  ],
                ],
              ),
            ),
      actions: [
        TextButton(
          onPressed: () => showDialog<void>(
            context: context,
            builder: (_) => DiagnosticsDialog(controller: controller),
          ),
          child: const Text('Diagnostics / logs'),
        ),
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Close'),
        ),
      ],
    );
  }
}
