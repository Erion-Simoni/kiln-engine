"""Acceptance runner guardrails, platform differences and generated fixture behavior."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace

REPO = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('export_scenarios', REPO / 'tests/exports/run_scenarios.py')
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class ExportScenarioTests(unittest.TestCase):
    def test_catalog_keeps_intermediate_input_audio_and_capacity_checks(self):
        cases = {case['id']: case for case in runner.load_catalog()}
        self.assertEqual(len(cases), 27)
        self.assertEqual(cases['advanced_animation']['env']['KILN_PIXEL_REQUIRE_BLEND'], '1')
        self.assertEqual(cases['world_pointer']['env']['KILN_PIXEL_TEST_POINTER'], '1')
        self.assertEqual(cases['character_states']['env']['KILN_PIXEL_TEST_ANIMATION_STATES'], '1')
        native = runner.build_plan(cases['rigged_cutscene'], 'native')
        browser = runner.build_plan(cases['rigged_cutscene'], 'browser')
        self.assertNotIn('KILN_PIXEL_EXPECT_AUDIO_STARTS', native['env'])
        self.assertEqual(browser['env']['KILN_PIXEL_EXPECT_AUDIO_STARTS'], '1')
        self.assertEqual(cases['sprite_overflow']['env']['KILN_EXPECT_SPRITE_DROPS'], '1')
        self.assertEqual(cases['sprite_offscreen']['env']['KILN_EXPECT_SPRITE_DROPS'], '0')
        self.assertEqual(cases['collider_shapes']['env']['KILN_PIXEL_EXPECT_GREEN_BOUNDS'], '144,14,176,46')
        self.assertEqual(cases['character_course']['project'], 'samples/character_course')
        self.assertEqual(cases['platformer_jumps']['project'], 'samples/platformer_jumps')
        self.assertEqual(cases['platforms_2d']['project'], 'samples/platforms_2d')
        self.assertEqual(cases['ccd_2d']['project'], 'samples/ccd_2d')
        self.assertEqual(cases['swept_sensors_2d']['project'], 'samples/swept_sensors_2d')
        self.assertEqual(cases['rotating_platforms_2d']['project'], 'samples/rotating_platforms_2d')
        self.assertEqual(cases['contact_save_2d']['project'], 'samples/contact_save_2d')

    def test_case_environment_never_inherits_another_scenarios_assertions(self):
        inherited = {'PATH': '/tools', 'CHROMIUM_PATH': '/chrome', 'KILN_PIXEL_TEST_POINTER': '1',
                     'KILN_PIXEL_EXPECT_AUDIO_STARTS': '2', 'WEB_ATLAS_EXPORT': '/old/game',
                     'KILN_EXPECT_SPRITE_DROPS': '1'}
        env = runner.isolated_environment({'KILN_PIXEL_SCENARIO': 'plain'}, inherited)
        self.assertEqual(env, {'PATH': '/tools', 'CHROMIUM_PATH': '/chrome', 'KILN_PIXEL_SCENARIO': 'plain'})
        self.assertIn('WEB_ATLAS_EXPORT', inherited)

    def test_first_failure_stops_later_cases_and_preserves_exit_status(self):
        cases = runner.load_catalog()[:3]
        plans = [runner.build_plan(c, 'native') for c in cases]
        calls = []
        def execute(command, **kwargs):
            calls.append((command, kwargs))
            return SimpleNamespace(returncode=17 if len(calls) == 2 else 0)
        self.assertEqual(runner.run_plans(plans, execute=execute, inherited={'PATH': '/tools'}), 17)
        self.assertEqual(len(calls), 2)
        self.assertFalse(calls[0][1]['check'])
        self.assertEqual(calls[1][1]['env']['KILN_PIXEL_SCENARIO'], 'projectile_range')

    def test_camera_edge_setup_is_fresh_repeatable_and_outside_paths_reject(self):
        case = next(c for c in runner.load_catalog() if c['id'] == 'camera_edge')
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / 'samples/camera_dead_zone/scripts'
            source.mkdir(parents=True)
            (source / 'main.ks').write_text('let x=180.0;')
            plan = runner.build_plan(case, 'browser', root=root)
            self.assertEqual(runner.run_setup(plan, root), 0)
            target = root / plan['env']['KILN_ATLAS_PROJECT']
            self.assertEqual((target / 'scripts/main.ks').read_text(), 'let x=220.0;')
            (target / 'stale').write_text('old')
            runner.run_setup(plan, root)
            self.assertFalse((target / 'stale').exists())
            for path in ['../outside', '/absolute', 'target/../../outside', 'samples/user_project']:
                with self.assertRaises(ValueError):
                    runner.relative_path(path, root, generated=True)

    def test_generated_stress_setup_failure_prevents_player_launch(self):
        case = next(c for c in runner.load_catalog() if c['id'] == 'sprite_overflow')
        plan = runner.build_plan(case, 'native')
        calls = []
        def execute(command, **kwargs):
            calls.append(command)
            return SimpleNamespace(returncode=9)
        self.assertEqual(runner.run_plans([plan], execute=execute), 9)
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][-1], '--visible')

    def test_unknown_case_and_malformed_catalog_fail_instead_of_skipping(self):
        with self.assertRaises(SystemExit) as raised:
            runner.main(['--backend', 'native', '--case', 'does_not_exist', '--dry-run'])
        self.assertEqual(raised.exception.code, 2)
        baseline = json.loads(runner.CATALOG.read_text())
        for mutate in [lambda c: c['cases'].append(c['cases'][0]),
                       lambda c: c['cases'][0]['env'].update({'BAD_FLAG': '1'}),
                       lambda c: c['cases'][0].update({'setup': {'kind': 'shell'}}),
                       lambda c: c['cases'][0]['env'].update({'KILN_PIXEL_EXPECT_GREEN_BOUNDS': '1,2,3'})]:
            data = json.loads(json.dumps(baseline))
            mutate(data)
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / 'bad.json'
                path.write_text(json.dumps(data))
                with self.assertRaises(ValueError):
                    runner.load_catalog(path)


if __name__ == '__main__':
    unittest.main()
