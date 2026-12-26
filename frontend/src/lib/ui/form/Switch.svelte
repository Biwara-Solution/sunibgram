<script lang="ts">
  interface Props {
    label: string;
    checked: boolean;
    disabled?: boolean;
    onChange: (checked: boolean) => void;
  }
  let { label, checked, disabled, onChange }: Props = $props();
</script>

<button type="button" role="switch" aria-checked={checked} aria-label={label} {disabled} class="switch" onclick={() => onChange(!checked)}>
  <span></span>
</button>
