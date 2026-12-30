import 'package:flutter/material.dart';
import 'theme.dart';

/// Polished Top-3 Stockfish lines + Maia-2 human probability bars.
class CandidateLines extends StatelessWidget {
  final List<Map<String, dynamic>> lines;
  final List<Map<String, dynamic>> maiaCandidates;
  final ValueChanged<String>? onSelectMove;
  final String? selectedMove;

  const CandidateLines({
    super.key,
    required this.lines,
    this.maiaCandidates = const [],
    this.onSelectMove,
    this.selectedMove,
  });

  String _formatScore(Map<String, dynamic>? score) {
    if (score == null) return '—';
    final kind = score['kind'];
    final value = (score['value'] as num?)?.toInt() ?? 0;
    if (kind == 'mate') {
      return value >= 0 ? 'M$value' : '-M${value.abs()}';
    }
    final pawns = value / 100.0;
    return '${pawns >= 0 ? '+' : ''}${pawns.toStringAsFixed(1)}';
  }

  Color _scoreColor(Map<String, dynamic>? score, ChessPalette p) {
    if (score == null) return Colors.white60;
    final kind = score['kind'];
    final value = (score['value'] as num?)?.toInt() ?? 0;
    if (kind == 'mate') return value >= 0 ? p.accent : p.threat;
    if (value >= 50) return p.accent;
    if (value <= -50) return p.threat;
    return Colors.white70;
  }

  @override
  Widget build(BuildContext context) {
    if (lines.isEmpty && maiaCandidates.isEmpty) {
      return const SizedBox.shrink();
    }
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
          if (lines.isNotEmpty) ...[
            const Row(
              children: [
                Icon(Icons.auto_graph, size: 13, color: Colors.white54),
                SizedBox(width: 5),
                Text(
                  'ENGINE LINES',
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w700,
                    letterSpacing: 0.8,
                    color: Colors.white54,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            for (var i = 0; i < lines.length && i < 3; i++) ...[
              Builder(
                builder: (_) {
                  final line = lines[i];
                  final mv = line['move'] as String?;
                  final isSelected = selectedMove != null && selectedMove == mv;
                  final sc = line['score'] as Map<String, dynamic>?;
                  final scColor = _scoreColor(sc, p);
                  return Padding(
                    padding: EdgeInsets.only(top: i == 0 ? 0 : 4),
                    child: InkWell(
                      borderRadius: BorderRadius.circular(8),
                      onTap: onSelectMove == null || mv == null
                          ? null
                          : () => onSelectMove!(mv),
                      child: AnimatedContainer(
                        duration: const Duration(milliseconds: 140),
                        padding: const EdgeInsets.symmetric(
                          horizontal: 7,
                          vertical: 5,
                        ),
                        decoration: BoxDecoration(
                          color: isSelected
                              ? p.accentSoft
                              : p.surfaceElevated.withValues(alpha: 0.55),
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(
                            color: isSelected ? p.accent : Colors.transparent,
                          ),
                        ),
                        child: Row(
                          children: [
                            Container(
                              width: 18,
                              height: 18,
                              alignment: Alignment.center,
                              decoration: BoxDecoration(
                                color: i == 0
                                    ? p.accent.withValues(alpha: 0.2)
                                    : Colors.white.withValues(alpha: 0.08),
                                borderRadius: BorderRadius.circular(5),
                              ),
                              child: Text(
                                '${i + 1}',
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w700,
                                  color: i == 0 ? p.accent : Colors.white60,
                                ),
                              ),
                            ),
                            const SizedBox(width: 7),
                            Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 5,
                                vertical: 2,
                              ),
                              decoration: BoxDecoration(
                                color: scColor.withValues(alpha: 0.14),
                                borderRadius: BorderRadius.circular(5),
                              ),
                              child: Text(
                                _formatScore(sc),
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w800,
                                  fontFamily: 'monospace',
                                  color: scColor,
                                ),
                              ),
                            ),
                            const SizedBox(width: 7),
                            Text(
                              mv ?? '',
                              style: const TextStyle(
                                fontSize: 12,
                                fontWeight: FontWeight.w700,
                                color: Colors.white,
                              ),
                            ),
                            const SizedBox(width: 6),
                            Expanded(
                              child: Text(
                                ((line['pv'] as List?) ?? const [])
                                    .skip(1)
                                    .take(4)
                                    .join(' '),
                                overflow: TextOverflow.ellipsis,
                                style: const TextStyle(
                                  fontSize: 11,
                                  color: Colors.white38,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  );
                },
              ),
            ],
          ],
          if (maiaCandidates.isNotEmpty) ...[
            if (lines.isNotEmpty) const Divider(height: 16),
            Row(
              children: [
                Icon(Icons.psychology_outlined, size: 13, color: p.maia),
                const SizedBox(width: 5),
                Text(
                  'MAIA HUMAN PICKS',
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w700,
                    letterSpacing: 0.8,
                    color: p.maia,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 5,
              children: [
                for (final item in maiaCandidates.take(3))
                  Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 8,
                      vertical: 4,
                    ),
                    decoration: BoxDecoration(
                      color: p.maia.withValues(alpha: 0.12),
                      borderRadius: BorderRadius.circular(7),
                      border: Border.all(
                        color: p.maia.withValues(alpha: 0.3),
                      ),
                    ),
                    child: Text(
                      '${item['move']}  ${(((item['prob'] as num?) ?? 0) * 100).round()}%',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                        fontFamily: 'monospace',
                        color: p.maia,
                      ),
                    ),
                  ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}
