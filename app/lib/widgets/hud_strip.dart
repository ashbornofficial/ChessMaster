import 'package:flutter/material.dart';
import 'studio_components.dart';
import 'theme.dart';

/// Ultra-slim studio-grade Floating HUD Strip showing Eval, Best, Maia, Threat & controls.
class HudStrip extends StatelessWidget {
  final String evalText;
  final String? bestMove;
  final String? maiaMove;
  final String? threatMove;
  final bool coachMode;
  final bool busy;
  final VoidCallback onPlay;
  final VoidCallback onToggleCoach;
  final VoidCallback onStop;
  final VoidCallback onExpand;

  const HudStrip({
    super.key,
    required this.evalText,
    this.bestMove,
    this.maiaMove,
    this.threatMove,
    required this.coachMode,
    required this.busy,
    required this.onPlay,
    required this.onToggleCoach,
    required this.onStop,
    required this.onExpand,
  });

  Widget _pill(String label, String value, Color color) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
    decoration: BoxDecoration(
      color: color.withValues(alpha: 0.13),
      borderRadius: BorderRadius.circular(7),
      border: Border.all(color: color.withValues(alpha: 0.32)),
    ),
    child: Text(
      label.isEmpty ? value : '$label $value',
      style: TextStyle(
        fontSize: 11,
        fontWeight: FontWeight.w700,
        fontFamily: 'monospace',
        color: color,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return GlassPanel(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
      borderRadius: 14,
      blur: 18,
      opacity: 0.58,
      child: Wrap(
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: 6,
        runSpacing: 6,
        children: [
          Container(
            width: 8,
            height: 8,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: busy ? p.maia : p.accent,
              boxShadow: [
                BoxShadow(
                  color: (busy ? p.maia : p.accent).withValues(alpha: 0.7),
                  blurRadius: 6,
                ),
              ],
            ),
          ),
          _pill('', evalText, p.accent),
          if (bestMove != null) _pill('★', bestMove!, Colors.white),
          if (maiaMove != null) _pill('M', maiaMove!, p.maia),
          if (threatMove != null) _pill('!', threatMove!, p.threat),
          IconButton(
            tooltip: 'Play next move',
            visualDensity: VisualDensity.compact,
            color: p.accent,
            onPressed: busy ? null : onPlay,
            icon: const Icon(Icons.play_arrow_rounded, size: 20),
          ),
          IconButton(
            tooltip: 'Toggle Coach arrows',
            visualDensity: VisualDensity.compact,
            color: coachMode ? p.info : Colors.white60,
            onPressed: onToggleCoach,
            icon: const Icon(Icons.visibility_outlined, size: 18),
          ),
          IconButton(
            tooltip: 'Stop',
            visualDensity: VisualDensity.compact,
            color: p.threat,
            onPressed: onStop,
            icon: const Icon(Icons.stop_rounded, size: 19),
          ),
          IconButton(
            tooltip: 'Expand full panel',
            visualDensity: VisualDensity.compact,
            onPressed: onExpand,
            icon: const Icon(Icons.open_in_full_rounded, size: 16),
          ),
        ],
      ),
    );
  }
}
