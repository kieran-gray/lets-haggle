import { Resvg } from '@resvg/resvg-js';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import satori from 'satori';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = join(root, 'public/og');
const fontDir = join(root, 'src/assets/fonts');

const toArrayBuffer = (buffer) =>
	buffer.buffer.slice(buffer.byteOffset, buffer.byteOffset + buffer.byteLength);
const loadFont = (name, file, weight, style = 'normal') => ({
	name,
	data: toArrayBuffer(readFileSync(join(fontDir, file))),
	weight,
	style
});

const fonts = [
	loadFont('Fraunces', 'Fraunces-400.ttf', 400),
	loadFont('Fraunces', 'Fraunces-600-italic.ttf', 600, 'italic'),
	loadFont('JetBrains Mono', 'JetBrainsMono-600.woff', 600)
];

const colors = {
	paper: '#f7f4ee',
	white: '#fffefa',
	ink: '#231f2e',
	muted: '#625c68',
	line: '#d8d1c5',
	plum: '#59456f',
	plumDark: '#372940',
	plumSoft: '#eee8f2',
	blue: '#47718d',
	brass: '#aa7b35',
	brassSoft: '#f3ead7',
	green: '#356b56',
	greenSoft: '#e2eee7'
};

const display = 'Fraunces';
const mono = 'JetBrains Mono';

const element = (type, style, children = []) => ({
	type,
	props: {
		style: type === 'div' && style.display == null ? { ...style, display: 'flex' } : style,
		children
	}
});

const dataUrl = (file, mime) =>
	`data:${mime};base64,${readFileSync(join(root, file)).toString('base64')}`;

const logoUrl = dataUrl('public/favicon.svg', 'image/svg+xml');
const portraitUrl = dataUrl('public/1706370611566.jpeg', 'image/jpeg');

const image = (src, style) => ({
	type: 'img',
	props: { src, style }
});

const rules = () => {
	const nodes = [];
	for (let x = 58; x < 1200; x += 82) {
		nodes.push(
			element('div', {
				position: 'absolute',
				top: '0px',
				bottom: '0px',
				left: `${x}px`,
				width: '1px',
				backgroundColor: 'rgba(89,69,111,0.06)'
			})
		);
	}
	for (let y = 56; y < 630; y += 82) {
		nodes.push(
			element('div', {
				position: 'absolute',
				left: '0px',
				right: '0px',
				top: `${y}px`,
				height: '1px',
				backgroundColor: 'rgba(89,69,111,0.06)'
			})
		);
	}
	return nodes;
};

const frame = (children) =>
	element(
		'div',
		{
			position: 'relative',
			width: '1200px',
			height: '630px',
			flexDirection: 'column',
			overflow: 'hidden',
			backgroundColor: colors.paper,
			color: colors.ink,
			fontFamily: mono
		},
		[
			...rules(),
			element('div', {
				position: 'absolute',
				top: '-250px',
				left: '330px',
				width: '620px',
				height: '620px',
				borderRadius: '999px',
				backgroundImage:
					'radial-gradient(circle, rgba(178,151,204,0.22), rgba(247,244,238,0) 70%)'
			}),
			...children
		]
	);

const wordmark = () =>
	element('div', { alignItems: 'center', gap: '13px' }, [
		image(logoUrl, { width: '38px', height: '38px' }),
		element(
			'span',
			{ fontFamily: mono, fontSize: 20, fontWeight: 600, letterSpacing: '-0.04em' },
			['lets haggle']
		)
	]);

const header = (label) =>
	element('div', { alignItems: 'center', justifyContent: 'space-between' }, [
		wordmark(),
		element(
			'div',
			{
				padding: '8px 14px',
				border: `1px solid ${colors.line}`,
				borderRadius: '999px',
				backgroundColor: 'rgba(255,254,250,0.72)',
				color: colors.muted,
				fontFamily: mono,
				fontSize: 12,
				fontWeight: 600,
				letterSpacing: '0.08em',
				textTransform: 'uppercase'
			},
			[label]
		)
	]);

const eyebrow = (text) =>
	element('div', { alignItems: 'center', gap: '12px', marginBottom: '22px' }, [
		element('div', { width: '26px', height: '2px', backgroundColor: colors.brass }),
		element(
			'span',
			{
				color: colors.muted,
				fontFamily: mono,
				fontSize: 12,
				fontWeight: 600,
				letterSpacing: '0.1em',
				textTransform: 'uppercase'
			},
			[text]
		)
	]);

const proposalRow = (label, value, accent = false) =>
	element(
		'div',
		{
			alignItems: 'center',
			justifyContent: 'space-between',
			padding: '14px 16px',
			borderBottom: `1px solid ${colors.line}`,
			backgroundColor: accent ? '#fffcf6' : colors.white
		},
		[
			element('span', { color: colors.muted, fontFamily: mono, fontSize: 11 }, [label]),
			element(
				'span',
				{ color: accent ? colors.brass : colors.ink, fontFamily: mono, fontSize: 11, fontWeight: 600 },
				[value]
			)
		]
	);

const proposal = (label, rows, customer = false) =>
	element(
		'div',
		{
			width: '206px',
			flexDirection: 'column',
			border: `1px solid ${customer ? '#c5a976' : colors.line}`,
			borderRadius: '5px',
			overflow: 'hidden',
			backgroundColor: colors.white
		},
		[
			element(
				'div',
				{
					padding: '12px 15px',
					backgroundColor: customer ? colors.brassSoft : '#f3f5f6',
					color: customer ? '#76521d' : colors.blue,
					fontFamily: mono,
					fontSize: 10,
					fontWeight: 600,
					letterSpacing: '0.08em'
				},
				[label]
			),
			...rows.map(([name, value, accent]) => proposalRow(name, value, accent))
		]
	);

const dealTable = () =>
	element(
		'div',
		{
			position: 'relative',
			width: '500px',
			alignItems: 'center',
			justifyContent: 'space-between',
			padding: '54px 28px 30px',
			border: `1px solid ${colors.line}`,
			borderRadius: '8px',
			backgroundColor: 'rgba(255,254,250,0.92)',
			boxShadow: '0 28px 55px rgba(55,41,64,0.18)'
		},
		[
			element(
				'div',
				{
					position: 'absolute',
					top: '0px',
					left: '0px',
					right: '0px',
					height: '38px',
					alignItems: 'center',
					justifyContent: 'space-between',
					padding: '0 14px',
					borderBottom: `1px solid ${colors.line}`,
					backgroundColor: '#fbfaf7'
				},
				[
					element('span', { fontFamily: mono, fontSize: 10, fontWeight: 600 }, ['YOUR OFFER']),
					element('span', { color: colors.brass, fontFamily: mono, fontSize: 9 }, ['1 change'])
				]
			),
			proposal('ORIGINAL', [
				['Plan', 'Studio'],
				['Monthly', '£79'],
				['Support', 'Email']
			]),
			element('div', { width: '32px', flexDirection: 'column', alignItems: 'center' }, [
				element('div', { width: '1px', height: '48px', backgroundColor: colors.line }),
				element(
					'div',
					{
						width: '30px',
						height: '30px',
						alignItems: 'center',
						justifyContent: 'center',
						border: `1px solid ${colors.plum}`,
						borderRadius: '999px',
						backgroundColor: colors.plumSoft,
						color: colors.plum,
						fontFamily: display,
						fontSize: 9
					},
					['LH']
				),
				element('div', { width: '1px', height: '48px', backgroundColor: colors.line })
			]),
			proposal(
				'CUSTOMER',
				[
					['Plan', 'Studio'],
					['Monthly', '£69', true],
					['Support', 'Email']
				],
				true
			)
		]
	);

const defaultCard = () =>
	frame([
		element('div', { position: 'relative', flexDirection: 'column', height: '100%', padding: '54px 64px' }, [
			header('For solopreneurs'),
			element('div', { flex: 1, alignItems: 'center', justifyContent: 'space-between', gap: '42px' }, [
				element('div', { width: '520px', flexDirection: 'column' }, [
					eyebrow('Flexible subscriptions'),
					element(
						'div',
						{
							fontFamily: display,
							fontSize: 70,
							fontWeight: 400,
							letterSpacing: '-0.05em',
							lineHeight: 0.94
						},
						['Let your customer']
					),
					element(
						'div',
						{
							color: colors.plum,
							fontFamily: display,
							fontSize: 70,
							fontStyle: 'italic',
							fontWeight: 600,
							letterSpacing: '-0.05em',
							lineHeight: 0.98
						},
						['start with a win.']
					),
					element(
						'p',
						{ color: colors.muted, fontFamily: mono, fontSize: 14, lineHeight: 1.5, marginTop: '24px' },
						['Let customers shape a package that fits, then agree the exact terms together.']
					)
				]),
				dealTable()
			]),
			element('div', { alignItems: 'center', justifyContent: 'space-between' }, [
				element('span', { color: colors.muted, fontFamily: mono, fontSize: 11 }, ['lets-haggle.com']),
				element('span', { color: colors.green, fontFamily: mono, fontSize: 11 }, [
					'Clear offers · Human decisions'
				])
			])
		])
	]);

const aboutCard = () =>
	frame([
		element('div', { position: 'relative', flexDirection: 'column', height: '100%', padding: '54px 64px' }, [
			header('About the maker'),
			element('div', { flex: 1, alignItems: 'center', justifyContent: 'space-between', gap: '64px' }, [
				element('div', { width: '660px', flexDirection: 'column' }, [
					eyebrow('Kieran Gray'),
					element(
						'div',
						{
							fontFamily: display,
							fontSize: 65,
							fontWeight: 400,
							letterSpacing: '-0.05em',
							lineHeight: 0.96
						},
						['I build Lets Haggle']
					),
					element(
						'div',
						{
							color: colors.plum,
							fontFamily: display,
							fontSize: 65,
							fontStyle: 'italic',
							fontWeight: 600,
							letterSpacing: '-0.05em',
							lineHeight: 1
						},
						['for other solopreneurs.']
					),
					element(
						'p',
						{ color: colors.muted, fontFamily: mono, fontSize: 14, lineHeight: 1.5, marginTop: '24px' },
						['I work alone, which means I can listen when a customer does not fit a neat pricing tier.']
					)
				]),
				element(
					'div',
					{
						position: 'relative',
						width: '270px',
						height: '340px',
						padding: '10px',
						border: `1px solid ${colors.line}`,
						backgroundColor: colors.white,
						boxShadow: '18px 22px 0 rgba(170,123,53,0.12)'
					},
					[
						image(portraitUrl, {
							width: '248px',
							height: '318px',
							objectFit: 'cover',
							objectPosition: 'center'
						})
					]
				)
			]),
			element('div', { alignItems: 'center', justifyContent: 'space-between' }, [
				element('span', { color: colors.muted, fontFamily: mono, fontSize: 11 }, ['lets-haggle.com/about']),
				element('span', { color: colors.brass, fontFamily: mono, fontSize: 11 }, [
					'Founder and only employee'
				])
			])
		])
	]);

async function render(card) {
	const svg = await satori(card, { width: 1200, height: 630, fonts });
	return new Resvg(svg).render().asPng();
}

async function write(name, card) {
	const output = join(outDir, `${name}.png`);
	const png = await render(card);
	writeFileSync(output, png);
	console.log(`  /og/${name}.png (${png.length} bytes)`);
}

rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });

console.log('Generating Lets Haggle OG cards...');
await write('default', defaultCard());
await write('about', aboutCard());
console.log('Done. 2 cards.');
