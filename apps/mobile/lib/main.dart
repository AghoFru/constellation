import 'package:flutter/material.dart';

void main() => runApp(const ConstellationApp());

class ConstellationApp extends StatelessWidget {
  const ConstellationApp({super.key});

  @override
  Widget build(BuildContext context) {
    const ink = Color(0xFF2A2925);
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      title: 'Constellation',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFFE96F51),
          brightness: Brightness.light,
        ),
        scaffoldBackgroundColor: const Color(0xFFF4EFE5),
        textTheme: Theme.of(context).textTheme.apply(
          bodyColor: ink,
          displayColor: ink,
          fontFamily: 'monospace',
        ),
        useMaterial3: true,
      ),
      home: const CompanionHome(),
    );
  }
}

enum CompanionState { resting, exploring, returned }

class CompanionHome extends StatefulWidget {
  const CompanionHome({super.key});

  @override
  State<CompanionHome> createState() => _CompanionHomeState();
}

class _CompanionHomeState extends State<CompanionHome> {
  CompanionState companionState = CompanionState.resting;
  bool isInterested = false;

  Future<void> explore() async {
    setState(() => companionState = CompanionState.exploring);
    await Future<void>.delayed(const Duration(milliseconds: 900));
    if (!mounted) return;
    setState(() => companionState = CompanionState.returned);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        backgroundColor: Colors.transparent,
        title: const Text(
          'CONSTELLATION',
          style: TextStyle(fontWeight: FontWeight.w700),
        ),
        actions: [
          IconButton(
            tooltip: 'Privacy activity',
            onPressed: () {},
            icon: const Icon(Icons.lock_outline_rounded),
          ),
        ],
      ),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 48),
          children: [
            const Text(
              'YOUR LITTLE SOCIAL SCOUT',
              style: TextStyle(
                color: Color(0xFF58705A),
                fontSize: 11,
                fontWeight: FontWeight.w700,
                letterSpacing: 1.8,
              ),
            ),
            const SizedBox(height: 12),
            const Text(
              'Let your agent go first.',
              style: TextStyle(
                fontSize: 42,
                fontWeight: FontWeight.w700,
                height: 0.98,
              ),
            ),
            const SizedBox(height: 24),
            CompanionRoom(state: companionState),
            const SizedBox(height: 16),
            FilledButton(
              onPressed: companionState == CompanionState.exploring
                  ? null
                  : explore,
              style: FilledButton.styleFrom(
                minimumSize: const Size.fromHeight(54),
                backgroundColor: const Color(0xFF2A2925),
                shape: const RoundedRectangleBorder(
                  borderRadius: BorderRadius.all(Radius.circular(4)),
                ),
              ),
              child: Text(
                companionState == CompanionState.exploring
                    ? 'Pip is exploring'
                    : 'Visit North Harbor',
              ),
            ),
            const SizedBox(height: 12),
            const PrivacyNote(),
            if (companionState == CompanionState.returned) ...[
              const SizedBox(height: 32),
              IntroductionCard(
                isInterested: isInterested,
                onInterested: () => setState(() => isInterested = true),
              ),
            ],
            const SizedBox(height: 38),
            const UnderstandingCard(),
          ],
        ),
      ),
    );
  }
}

class CompanionRoom extends StatelessWidget {
  const CompanionRoom({required this.state, super.key});

  final CompanionState state;

  String get message => switch (state) {
    CompanionState.resting => 'I am ready when you are.',
    CompanionState.exploring => 'I will have a quiet look around...',
    CompanionState.returned => 'I met someone interesting.',
  };

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 330,
      decoration: BoxDecoration(
        color: const Color(0xFFBED7CB),
        border: Border.all(color: const Color(0xFF2A2925), width: 3),
        borderRadius: const BorderRadius.vertical(
          top: Radius.circular(120),
          bottom: Radius.circular(10),
        ),
      ),
      child: Stack(
        alignment: Alignment.center,
        children: [
          const Positioned(top: 36, right: 42, child: Moon()),
          Positioned(
            top: 28,
            left: 24,
            child: Container(
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: const Color(0xFFFFFAF0),
                border: Border.all(width: 2),
                borderRadius: const BorderRadius.all(Radius.circular(12)),
              ),
              child: Text(message, style: const TextStyle(fontSize: 11)),
            ),
          ),
          const Positioned(bottom: 38, child: OvalRug()),
          AnimatedAlign(
            duration: const Duration(milliseconds: 500),
            curve: Curves.easeInOut,
            alignment: state == CompanionState.exploring
                ? const Alignment(0.48, 0.55)
                : const Alignment(0, 0.55),
            child: const LittlePal(),
          ),
        ],
      ),
    );
  }
}

class Moon extends StatelessWidget {
  const Moon({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 50,
      height: 50,
      decoration: const BoxDecoration(
        color: Color(0xFFFFF4B8),
        shape: BoxShape.circle,
      ),
    );
  }
}

class OvalRug extends StatelessWidget {
  const OvalRug({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 190,
      height: 52,
      decoration: const BoxDecoration(
        color: Color(0xFFE78A69),
        borderRadius: BorderRadius.all(Radius.elliptical(100, 30)),
      ),
    );
  }
}

class LittlePal extends StatelessWidget {
  const LittlePal({super.key});

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 100,
      height: 128,
      child: Stack(
        alignment: Alignment.center,
        children: [
          const Positioned(left: 5, top: 11, child: PalEar(turns: -0.08)),
          const Positioned(right: 5, top: 11, child: PalEar(turns: 0.08)),
          Positioned(
            bottom: 0,
            child: Container(
              width: 62,
              height: 66,
              decoration: BoxDecoration(
                color: const Color(0xFFE96F51),
                border: Border.all(width: 3),
                borderRadius: const BorderRadius.all(Radius.circular(22)),
              ),
            ),
          ),
          Positioned(
            top: 26,
            child: Container(
              width: 88,
              height: 72,
              decoration: BoxDecoration(
                color: const Color(0xFFF39B72),
                border: Border.all(width: 3),
                borderRadius: const BorderRadius.all(Radius.circular(38)),
              ),
              child: const Row(
                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                children: [Eye(), Eye()],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class PalEar extends StatelessWidget {
  const PalEar({required this.turns, super.key});

  final double turns;

  @override
  Widget build(BuildContext context) {
    return Transform.rotate(
      angle: turns * 6.283,
      child: Container(
        width: 34,
        height: 45,
        decoration: BoxDecoration(
          color: const Color(0xFFF39B72),
          border: Border.all(width: 3),
          borderRadius: const BorderRadius.all(Radius.circular(18)),
        ),
      ),
    );
  }
}

class Eye extends StatelessWidget {
  const Eye({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 8,
      height: 12,
      decoration: const BoxDecoration(
        color: Color(0xFF2A2925),
        shape: BoxShape.circle,
      ),
    );
  }
}

class PrivacyNote extends StatelessWidget {
  const PrivacyNote({super.key});

  @override
  Widget build(BuildContext context) {
    return const Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Icon(Icons.shield_outlined, size: 18, color: Color(0xFF58705A)),
        SizedBox(width: 10),
        Expanded(
          child: Text(
            'Your private traits stay home. Every real step requires your approval.',
            style: TextStyle(fontSize: 11, height: 1.5),
          ),
        ),
      ],
    );
  }
}

class IntroductionCard extends StatelessWidget {
  const IntroductionCard({
    required this.isInterested,
    required this.onInterested,
    super.key,
  });

  final bool isInterested;
  final VoidCallback onInterested;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(24),
      decoration: BoxDecoration(
        color: const Color(0xFFFFFAF0),
        border: Border.all(width: 2),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text(
            'PIP BROUGHT SOMETHING HOME',
            style: TextStyle(color: Color(0xFF58705A), fontSize: 10),
          ),
          const SizedBox(height: 12),
          const Text(
            'Rowan may belong in your constellation.',
            style: TextStyle(
              fontSize: 28,
              fontWeight: FontWeight.w700,
              height: 1.05,
            ),
          ),
          const SizedBox(height: 16),
          const Text(
            'Both agents confirmed your major boundaries. You share curiosity, kindness, '
            'small concerts, and unhurried local adventures.',
            style: TextStyle(height: 1.55),
          ),
          const SizedBox(height: 18),
          FilledButton(
            onPressed: isInterested ? null : onInterested,
            child: Text(
              isInterested
                  ? 'Interest saved privately'
                  : 'Open to an introduction',
            ),
          ),
          if (isInterested) ...[
            const SizedBox(height: 10),
            const Text(
              'Rowan will not know unless they independently agree.',
              style: TextStyle(color: Color(0xFF58705A), fontSize: 10),
            ),
          ],
        ],
      ),
    );
  }
}

class UnderstandingCard extends StatelessWidget {
  const UnderstandingCard({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(22),
      decoration: BoxDecoration(
        border: Border.all(color: const Color(0xFFCFC5B4)),
      ),
      child: const Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'PIP\'S NOTEBOOK',
            style: TextStyle(color: Color(0xFF58705A), fontSize: 10),
          ),
          SizedBox(height: 10),
          Text(
            'How Pip understands you',
            style: TextStyle(fontSize: 24, fontWeight: FontWeight.w700),
          ),
          SizedBox(height: 18),
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text('You want a few deeper connections'),
            subtitle: Text('Certain, you told me'),
            trailing: Icon(Icons.edit_outlined),
          ),
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text('Quiet adventures energize you'),
            subtitle: Text('Likely, Sunday reflection'),
            trailing: Icon(Icons.visibility_off_outlined),
          ),
        ],
      ),
    );
  }
}
