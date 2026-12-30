import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'theme.dart';

class BoardArrow {
  final String uci;
  final Color color;
  final double opacity;
  const BoardArrow({
    required this.uci,
    required this.color,
    this.opacity = 0.85,
  });
}

/// Live compact vector chessboard rendered directly from a FEN string.
/// Automatically adopts the active [ChessPalette] board squares, draws crisp
/// edge coordinates, last-move highlights, shadows, and suggestion arrows.
class MiniBoard extends StatelessWidget {
  final String? fen;
  final bool flipped;
  final String? lastMove;
  final List<BoardArrow> arrows;
  final double size;

  const MiniBoard({
    super.key,
    required this.fen,
    this.flipped = false,
    this.lastMove,
    this.arrows = const [],
    this.size = 192,
  });

  @override
  Widget build(BuildContext context) {
    final placement = fen?.split(' ').firstOrNull;
    if (placement == null || placement.isEmpty) {
      return const SizedBox.shrink();
    }
    final p = ChessPalette.of(context);
    return Center(
      child: Container(
        width: size + 2,
        height: size + 2,
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(10),
          border: Border.all(color: p.border, width: 1.2),
          boxShadow: [
            BoxShadow(
              color: Colors.black.withValues(alpha: 0.42),
              blurRadius: 16,
              offset: const Offset(0, 6),
            ),
          ],
        ),
        clipBehavior: Clip.antiAlias,
        child: CustomPaint(
          size: Size(size, size),
          painter: _MiniBoardPainter(
            placement: placement,
            flipped: flipped,
            lastMove: lastMove,
            arrows: arrows,
            light: p.boardLight,
            dark: p.boardDark,
            lastMoveColor: p.lastMove,
          ),
        ),
      ),
    );
  }
}

class _MiniBoardPainter extends CustomPainter {
  final String placement;
  final bool flipped;
  final String? lastMove;
  final List<BoardArrow> arrows;
  final Color light;
  final Color dark;
  final Color lastMoveColor;

  _MiniBoardPainter({
    required this.placement,
    required this.flipped,
    required this.lastMove,
    required this.arrows,
    required this.light,
    required this.dark,
    required this.lastMoveColor,
  });

  static const _glyphs = <String, String>{
    'K': '♔',
    'Q': '♕',
    'R': '♖',
    'B': '♗',
    'N': '♘',
    'P': '♙',
    'k': '♚',
    'q': '♛',
    'r': '♜',
    'b': '♝',
    'n': '♞',
    'p': '♟',
  };

  Offset _squareCenter(int file, int rank, double sq) {
    final col = flipped ? 7 - file : file;
    final row = flipped ? rank : 7 - rank;
    return Offset((col + 0.5) * sq, (row + 0.5) * sq);
  }

  (int, int)? _parseSquare(String sq) {
    if (sq.length != 2) return null;
    final file = sq.codeUnitAt(0) - 97;
    final rank = sq.codeUnitAt(1) - 49;
    if (file < 0 || file > 7 || rank < 0 || rank > 7) return null;
    return (file, rank);
  }

  @override
  void paint(Canvas canvas, Size size) {
    final sq = size.width / 8;
    final paint = Paint();

    for (var row = 0; row < 8; row++) {
      for (var col = 0; col < 8; col++) {
        paint.color = (row + col).isEven ? light : dark;
        canvas.drawRect(Rect.fromLTWH(col * sq, row * sq, sq, sq), paint);
      }
    }

    // Subtle edge coordinates (a-h on bottom rank, 1-8 on left file).
    final coordStyleSize = (sq * 0.24).clamp(6.0, 9.0);
    for (var i = 0; i < 8; i++) {
      final rankLabel = flipped ? '${i + 1}' : '${8 - i}';
      final rankPainter = TextPainter(
        text: TextSpan(
          text: rankLabel,
          style: TextStyle(
            fontSize: coordStyleSize,
            fontWeight: FontWeight.w700,
            color: i.isEven ? dark : light,
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      rankPainter.paint(canvas, Offset(2, i * sq + 1));

      final fileCode = flipped ? 104 - i : 97 + i;
      final filePainter = TextPainter(
        text: TextSpan(
          text: String.fromCharCode(fileCode),
          style: TextStyle(
            fontSize: coordStyleSize,
            fontWeight: FontWeight.w700,
            color: (7 + i).isEven ? dark : light,
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      filePainter.paint(
        canvas,
        Offset(
          (i + 1) * sq - filePainter.width - 2,
          size.height - filePainter.height - 1,
        ),
      );
    }

    // Highlight last move squares.
    if (lastMove != null && lastMove!.length >= 4) {
      paint.color = lastMoveColor;
      for (final part in [
        lastMove!.substring(0, 2),
        lastMove!.substring(2, 4),
      ]) {
        final pos = _parseSquare(part);
        if (pos == null) continue;
        final col = flipped ? 7 - pos.$1 : pos.$1;
        final row = flipped ? pos.$2 : 7 - pos.$2;
        canvas.drawRect(Rect.fromLTWH(col * sq, row * sq, sq, sq), paint);
      }
    }

    // Draw pieces from FEN placement.
    final rows = placement.split('/');
    if (rows.length == 8) {
      final fontSize = sq * 0.78;
      for (var fenRow = 0; fenRow < 8; fenRow++) {
        var file = 0;
        final rank = 7 - fenRow;
        for (final ch in rows[fenRow].split('')) {
          final digit = int.tryParse(ch);
          if (digit != null) {
            file += digit;
            continue;
          }
          if (file >= 8) break;
          final glyph = _glyphs[ch];
          if (glyph != null) {
            final isWhite = ch == ch.toUpperCase();
            final center = _squareCenter(file, rank, sq);
            final painter = TextPainter(
              text: TextSpan(
                text: glyph,
                style: TextStyle(
                  fontSize: fontSize,
                  height: 1,
                  color: isWhite
                      ? const Color(0xfffafafa)
                      : const Color(0xff14171a),
                  shadows: [
                    Shadow(
                      color: isWhite
                          ? Colors.black.withValues(alpha: 0.72)
                          : Colors.white.withValues(alpha: 0.25),
                      blurRadius: 2.5,
                      offset: const Offset(0, 1),
                    ),
                  ],
                ),
              ),
              textDirection: TextDirection.ltr,
            )..layout();
            painter.paint(
              canvas,
              center - Offset(painter.width / 2, painter.height / 2),
            );
          }
          file++;
        }
      }
    }

    // Draw arrows (Multi-PV / Maia / Threat).
    for (final arrow in arrows.reversed) {
      if (arrow.uci.length < 4) continue;
      final from = _parseSquare(arrow.uci.substring(0, 2));
      final to = _parseSquare(arrow.uci.substring(2, 4));
      if (from == null || to == null) continue;
      final p1 = _squareCenter(from.$1, from.$2, sq);
      final p2 = _squareCenter(to.$1, to.$2, sq);
      final delta = p2 - p1;
      final len = delta.distance;
      if (len < 1) continue;
      final dir = delta / len;
      final headLen = sq * 0.44;
      final shaftEnd = p2 - dir * (headLen * 0.65);

      final arrowPaint = Paint()
        ..color = arrow.color.withValues(alpha: arrow.opacity)
        ..strokeWidth = sq * 0.17
        ..strokeCap = StrokeCap.round;
      canvas.drawLine(p1, shaftEnd, arrowPaint);

      final perp = Offset(-dir.dy, dir.dx);
      final path = Path()
        ..moveTo(p2.dx, p2.dy)
        ..lineTo(
          p2.dx - dir.dx * headLen + perp.dx * (headLen * 0.56),
          p2.dy - dir.dy * headLen + perp.dy * (headLen * 0.56),
        )
        ..lineTo(
          p2.dx - dir.dx * headLen - perp.dx * (headLen * 0.56),
          p2.dy - dir.dy * headLen - perp.dy * (headLen * 0.56),
        )
        ..close();
      canvas.drawPath(
        path,
        Paint()..color = arrow.color.withValues(alpha: arrow.opacity),
      );
    }
  }

  @override
  bool shouldRepaint(covariant _MiniBoardPainter old) =>
      old.placement != placement ||
      old.flipped != flipped ||
      old.lastMove != lastMove ||
      old.light != light ||
      old.dark != dark ||
      !_sameArrows(old.arrows, arrows);

  bool _sameArrows(List<BoardArrow> a, List<BoardArrow> b) {
    if (a.length != b.length) return false;
    for (var i = 0; i < math.min(a.length, b.length); i++) {
      if (a[i].uci != b[i].uci ||
          a[i].color != b[i].color ||
          a[i].opacity != b[i].opacity) {
        return false;
      }
    }
    return true;
  }
}
