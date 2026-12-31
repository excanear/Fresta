# 2. A IA roda só em máquinas do usuário

Data: 2026-12-30. **Alterada pela decisão 8:** a IA externa passou a ser uma opção. O que segue vale para o Ollama.

**Decisão:** usar o Ollama neste computador ou em outra máquina do usuário. Sem provedor externo.

**Como o código garante isso**
- `core::endpoint` aceita apenas loopback, redes privadas e a faixa 100.64.0.0/10 (VPNs em malha).
- Nomes são resolvidos uma vez, todos os IPs são conferidos e a conexão usa exatamente esses IPs. Redirecionamentos e proxies ficam desligados.
- Modelos com `remote_host` são bloqueados: o Ollama os lista como locais, mas processa na nuvem.

**Modelo mínimo:** 98.304 tokens de contexto e suporte a ferramentas. A primeira chamada do Strix 1.8.1 tem 54.008 tokens, e o resto precisa caber o trabalho. O primeiro limite, 65.536, deixava menos de 12 mil. O qwen2.5:3b (32.768) não serve. Veja a decisão 4.

**Limites conhecidos**
- O aplicativo confere a máquina configurada. Não há como provar que ela própria não repassa pedidos a terceiros.
- O contexto conferido é o máximo do modelo. Falta definir o `num_ctx` efetivo ao iniciar avaliações.
- Por `http`, os dados trafegam sem criptografia na rede.
