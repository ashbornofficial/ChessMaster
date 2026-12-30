import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'theme.dart';

/// Polished move timeline with opening ECO badge, accuracy summary & Copy PGN.
class GameHistoryPanel extends StatelessWidget {
  final List<Map<String, dynamic>> history;
  final Map<String, dynamic>? opening;
  final Map<String, dynamic>? accuracy;
  final Future<String> Function()? onExportPgn;

  const GameHistoryPanel({
    super.key,
    required this.history,
    this.opening,
    this.accuracy,
    this.onExportPgn,
  });

  Color _classColor(String? kind, ChessPalette p) => switch (kind) {
    'best' => p.accent,
    'excellent' => p.accent.withValues(alpha: 0.8),
    'good' => Colors.white70,
    'inaccuracy' => p.maia,
    'mistake' => const Color(0xfffb923c),
    'blunder' => p.threat,
    _ => Colors.white60,
  };

  String _classGlyph(String? kind) => switch (kind) {
    'inaccuracy' => '?!',
    'mistake' => '?',
    'blunder' => '??',
    'best' => '!',
    _ => '',
  };

  @override
  Widget build(BuildContext context) {
    if (history.isEmpty && opening == null) return const SizedBox.shrink();
    final p = ChessPalette.of(context);
    return Container(
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: p.canvas.withValues(alpha: 0.65),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              if (opening != null) ...[
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 5,
                    vertical: 2,
                  ),
                  decoration: BoxDecoration(
                    color: p.accentSoft,
                    borderRadius: BorderRadius.circular(5),
                  ),
                  child: Text(
                    '${opening!['eco']}',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.w800,
                      fontFamily: 'monospace',
                      color: p.accent,
                    ),
                  ),
                ),
                const SizedBox(width: 6),
              ],
              Expanded(
                child: Text(
                  opening != null ? '${opening!['name']}' : 'MOVES',
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: opening != null ? 11.5 : 10,
                    color: opening != null ? Colors.white : Colors.white54,
                    fontWeight: FontWeight.w700,
                    letterSpacing: opening != null ? 0 : 0.8,
                  ),
                ),
              ),
              if (onExportPgn != null && history.isNotEmpty)
                TextButton.icon(
                  style: TextButton.styleFrom(
                    foregroundColor: p.accent,
                    visualDensity: VisualDensity.compact,
                    padding: const EdgeInsets.symmetric(horizontal: 6),
                    minimumSize: const Size(0, 26),
                  ),
                  onPressed: () async {
                    final pgn = await onExportPgn!();
                    await Clipboard.setData(ClipboardData(text: pgn));
                    if (context.mounted) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        const SnackBar(
                          content: Text('PGN copied to clipboard'),
                          duration: Duration(seconds: 2),
                        ),
                      );
                    }
                  },
                  icon: const Icon(Icons.copy_rounded, size: 12),
                  label: const Text('PGN', style: TextStyle(fontSize: 11)),
                ),
            ],
          ),
          if (accuracy != null) ...[
            const SizedBox(height: 5),
            Row(
              children: [
                Text(
                  'White ${(accuracy!['white'] as num?)?.toStringAsFixed(1) ?? '—'}%',
                  style: TextStyle(
                    fontSize: 10.5,
                    fontWeight: FontWeight.w600,
                    color: p.accent,
                  ),
                ),
                const SizedBox(width: 10),
                Text(
                  'Black ${(accuracy!['black'] as num?)?.toStringAsFixed(1) ?? '—'}%',
                  style: const TextStyle(fontSize: 10.5, color: Colors.white60),
                ),
              ],
            ),
          ],
          if (history.isNotEmpty) ...[
            const SizedBox(height: 7),
            Wrap(
              spacing: 5,
              runSpacing: 4,
              children: [
                for (final entry in history)
                  Builder(
                    builder: (_) {
                      final ply = (entry['ply'] as num?)?.toInt() ?? 0;
                      final moveNumber = (ply + 1) ~/ 2;
                      final isWhite = ply.isOdd;
                      final cls = entry['class'] as String?;
                      final glyph = _classGlyph(cls);
                      final color = _classColor(cls, p);
                      return Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 5,
                          vertical: 2,
                        ),
                        decoration: BoxDecoration(
                          color: p.surfaceElevated.withValues(alpha: 0.7),
                          borderRadius: BorderRadius.circular(5),
                        ),
                        child: Text(
                          '${isWhite ? '$moveNumber.' : ''}${entry['move']}$glyph',
                          style: TextStyle(
                            fontSize: 11,
                            fontFamily: 'monospace',
                            fontWeight: FontWeight.w600,
                            color: color,
                          ),
                        ),
                      );
                    },
                  ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}
