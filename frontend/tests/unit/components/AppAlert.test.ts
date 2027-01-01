import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'

import AppAlert from '@/app/components/AppAlert.vue'

describe('AppAlert', () => {
  it('renders the message inside an alert', () => {
    const wrapper = mount(AppAlert, {
      props: { message: 'Could not load the catalog.', tone: 'error' },
    })

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('Could not load the catalog.')
  })

  it('renders the action slot inside the alert', () => {
    const wrapper = mount(AppAlert, {
      props: { message: 'Could not load.', tone: 'error', dismissible: false },
      slots: {
        action: '<button data-testid="retry">Retry</button>',
      },
    })

    const alert = wrapper.find('[role="alert"]')
    expect(alert.exists()).toBe(true)
    expect(alert.find('[data-testid="retry"]').exists()).toBe(true)
  })

  it('renders no dismiss button when dismissible is false', () => {
    const wrapper = mount(AppAlert, {
      props: { message: 'Hello', dismissible: false },
    })

    expect(wrapper.find('button[aria-label="Close"]').exists()).toBe(false)
  })
})
